use proc_macro::{self, TokenStream};
use proc_macro2::TokenStream as TokenStream2;
use proc_macro2::{Ident, Span};
use quote::{quote, ToTokens};
use syn::punctuated::Punctuated;
use syn::{parse_macro_input, DeriveInput, FieldsNamed, Lit, Meta, NestedMeta, Token};

#[proc_macro_derive(
    CreateInsertableStruct,
    attributes(non_new_fields, diesel, insertable_ts_type)
)]
pub fn create_insertable_struct(input: TokenStream) -> TokenStream {
    let DeriveInput {
        ident, data, attrs, ..
    } = parse_macro_input!(input);

    let mut optional_imports = quote! {};

    let db_attrs = if cfg!(feature = "db") {
        let diesel_attrs: Vec<&syn::Attribute> = attrs
            .iter()
            .filter(|attr| attr.path.is_ident("diesel"))
            .collect();

        assert!(
            !diesel_attrs.is_empty(),
            "derive(CreateInsertableStruct) requires a diesel(table_name = \"...\") attribute (diesel attrs is empty)"
        );

        let table_name_attr = diesel_attrs.into_iter().find(|attr| {
            let tokens = attr.to_token_stream().into_iter().collect::<Vec<_>>();
            tokens
                .iter()
                .any(|token| token.to_string().contains("table_name"))
        });

        assert!(
            table_name_attr.is_some(),
            "derive(CreateInsertableStruct) requires a diesel(table_name = \"...\") attribute (no table_name attr found)"
        );

        let table_name_attr = table_name_attr.unwrap(); // Safety: We just checked that it is some

        optional_imports.extend(quote! {
            #[cfg(feature = "db")]
            use diesel::prelude::*;
        });

        quote! {
            #[derive(Insertable, AsChangeset)]
            #[diesel(treat_none_as_null = true)]
            #table_name_attr
        }
    } else {
        TokenStream2::default()
    };

    let ts_attrs = if cfg!(feature = "ts") {
        quote! {
            #[derive(TS)]
            #[ts(export)]
        }
    } else {
        TokenStream2::default()
    };

    let utoipa_attrs = if cfg!(feature = "utoipa") {
        quote! {
            #[derive(utoipa::ToSchema)]
        }
    } else {
        TokenStream2::default()
    };

    let non_new_fields_attr = attrs
        .iter()
        .find(|attr| attr.path.is_ident("non_new_fields"));

    let non_new_field_names: Vec<String> = match non_new_fields_attr {
        Some(attr) => parse_non_new_fields(attr),
        None => vec![
            "created_at".to_string(),
            "updated_at".to_string(),
            "id".to_string(),
        ],
    };

    let struct_token = match data {
        syn::Data::Struct(s) => s,
        _ => panic!("derive(CreateFilter) only supports structs"),
    };

    let fields = match struct_token.fields {
        syn::Fields::Named(FieldsNamed { named, .. }) => named,
        _ => panic!("derive(CreateFilter) only supports named fields"),
    };

    let fields: Vec<_> = fields
        .iter()
        .filter_map(|f| match f.ident {
            Some(ref i) => Some((i, &f.ty, &f.attrs)),
            None => None,
        })
        .collect();

    let mut filtered_field_declarations = TokenStream2::default();
    let mut into_field_declaration = TokenStream2::default();
    let mut into_ref_field_declaration = TokenStream2::default();

    fields.into_iter().for_each(|(field, ftype, attrs)| {
        if non_new_field_names.contains(&field.to_string()) {
            return;
        }

        if let Some(attr) = attrs
            .iter()
            .find(|attr| attr.path.is_ident("insertable_ts_type"))
        {
            let ts_type = match attr.parse_args() {
                Ok(Meta::NameValue(nv)) => {
                    if nv.path.is_ident("type") {
                        nv.lit
                    } else {
                        panic!("insertable_ts_type must be type = \"...\"")
                    }
                }
                _ => panic!("insertable_ts_type must be type = \"...\""),
            };

            filtered_field_declarations.extend(quote! {
                #[ts(type = #ts_type)]
                pub #field: #ftype,
            });
        } else {
            filtered_field_declarations.extend(quote! {
                pub #field: #ftype,
            });
        }

        into_field_declaration.extend::<TokenStream2>(quote! { #field : self.#field, });
        into_ref_field_declaration.extend::<TokenStream2>(quote! { #field : self.#field.clone(), });
    });

    let struct_name = Ident::new(&format!("Insertable{}", ident), Span::call_site());

    let output = quote! {

        use crate::util::*;
        #optional_imports

        #[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
        #db_attrs
        #ts_attrs
        #utoipa_attrs
        pub struct #struct_name {
            #filtered_field_declarations
        } impl Into<#struct_name> for #ident {
            fn into(self) -> #struct_name {
                #struct_name {
                    #into_field_declaration
                }
            }
        } impl Into<#struct_name> for &#ident {
            fn into(self) -> #struct_name {
                #struct_name {
                    #into_ref_field_declaration
                }
            }
        }
    };

    output.into()
}

fn parse_non_new_fields(attr: &syn::Attribute) -> Vec<String> {
    let parsed = attr
        .parse_args_with(Punctuated::<NestedMeta, Token![,]>::parse_terminated)
        .unwrap_or_else(|err| panic!("non_new_fields failed to parse arguments with error: {err}"));

    parsed
        .into_iter()
        .enumerate()
        .map(|(index, nested)| match nested {
            NestedMeta::Meta(Meta::Path(path)) => path
                .get_ident()
                .unwrap_or_else(|| {
                    panic!("non_new_fields failed to get identifier off path at index {index}")
                })
                .to_string(),
            NestedMeta::Lit(Lit::Str(s)) => s.value(),
            _ => panic!("non_new_fields must be a list of identifiers or strings"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_non_new_fields;
    use syn::parse_quote;

    #[test]
    fn parses_multiple_identifier_fields() {
        let attr: syn::Attribute = parse_quote!(#[non_new_fields(post_id, created_at, updated_at)]);

        assert_eq!(
            parse_non_new_fields(&attr),
            vec![
                "post_id".to_string(),
                "created_at".to_string(),
                "updated_at".to_string()
            ]
        );
    }

    #[test]
    fn parses_multiple_string_fields() {
        let attr: syn::Attribute = parse_quote!(#[non_new_fields("post_id", "created_at")]);

        assert_eq!(
            parse_non_new_fields(&attr),
            vec!["post_id".to_string(), "created_at".to_string()]
        );
    }

    #[test]
    fn parses_single_identifier_field() {
        let attr: syn::Attribute = parse_quote!(#[non_new_fields(post_id)]);

        assert_eq!(parse_non_new_fields(&attr), vec!["post_id".to_string()]);
    }

    #[test]
    fn parses_single_string_field() {
        let attr: syn::Attribute = parse_quote!(#[non_new_fields("post_id")]);

        assert_eq!(parse_non_new_fields(&attr), vec!["post_id".to_string()]);
    }
}
