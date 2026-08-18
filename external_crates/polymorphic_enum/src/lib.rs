use proc_macro::TokenStream;
use quote::ToTokens;
use std::clone::Clone;
use syn::punctuated::Punctuated;
use syn::{FnArg, Token};

fn get_tree_paths(tree: &syn::UseTree, path: Option<syn::Path>) -> Vec<syn::Path> {
    let mut paths = vec![];
    match tree {
        syn::UseTree::Path(path) => {
            paths.extend(get_tree_paths(path.tree.as_ref(), Some(path.ident.clone().into())));
        }
        syn::UseTree::Group(group) => {
            for item in group.items.iter() {
                paths.extend(get_tree_paths(item, path.clone()));
            }
        }
        syn::UseTree::Name(name) => {
            let Some(mut path) = path else {
                paths.push(name.ident.clone().into());

                return paths;
            };

            path.segments.push(name.ident.clone().into());

            paths.push(path);
        }
        syn::UseTree::Rename(rename) => {
            panic!("use rename not supported");
        }
        syn::UseTree::Glob(_) => panic!("use globs are not supported"),
    };

    paths
}

const STRUCT_NAME: &str = "Struct";
fn struct_ident() -> syn::Ident {
    syn::Ident::new(STRUCT_NAME, proc_macro::Span::call_site().into())
}
fn struct_type() -> syn::Type {
    syn::Type::Path(syn::TypePath {
        qself: None,
        path: syn::Path::from(struct_ident()),
    })
}

/*
    Automatically generate a struct for each variant of an enum. Convert the enum such that each variant holds an instance of its corresponding struct.
    Implement a given trait on the newly generated enum. For each trait method, match on the enum variant and call the method on the underlying struct.
    Implement From and Into for each enum variant/struct pair.
    Generate a declarative macro that is named the lowercase of the enum name. It is the same as vec!, but automatically calls .into() on each element.
*/
#[proc_macro]
pub fn polymorphic_enum(input: TokenStream) -> TokenStream {
    // This functional-style macro expects a trait definition, followed by an enum definition. Parse them.
    let input = syn::parse_macro_input!(input as syn::File);

    let mut trait_items = vec![];

    let mut use_items = vec![];

    let mut struct_attrs = vec![];

    let mut impl_items = vec![];

    let _enum;

    if input.items.len() > 2 {
        trait_items.push(match &input.items[0] {
            syn::Item::Trait(trait_item) => trait_item,
            _ => panic!("Expected a trait definition as the first item."),
        });

        let has_struct_definition = false;
        for item in &input.items[1..input.items.len() - 1] {
            match item as &syn::Item {
                syn::Item::Trait(trait_item) => trait_items.push(trait_item),
                syn::Item::Struct(struct_item)
                    if matches!(struct_item.fields, syn::Fields::Unit)
                        && struct_item.ident.to_string() == "Struct".to_string()
                        && !has_struct_definition =>
                {
                    struct_attrs = struct_item.attrs.clone();
                }
                syn::Item::Struct(_) if has_struct_definition => {
                    panic!("Expected only one unit struct definition")
                }
                syn::Item::Struct(_) => {
                    panic!(
                        "Expected a unit struct definition with the name \"{}\"",
                        STRUCT_NAME
                    )
                }
                syn::Item::Use(use_item) => {
                    use_items.extend(get_tree_paths(&use_item.tree, None));
                }
                syn::Item::Impl(impl_item_) if impl_item_.trait_.is_none() => {
                    panic!(
                        "Expected an impl definition of the trait type for \"{}\"",
                        STRUCT_NAME
                    )
                }
                syn::Item::Impl(impl_item_) if impl_item_.self_ty == Box::new(struct_type()) => {
                    let trait_path = impl_item_.trait_.clone().unwrap().1;

                    if !trait_items
                        .iter()
                        .map(|syn::ItemTrait { ident, .. }| ident.clone().into())
                        .any(|path: syn::Path| path == trait_path)
                    {
                        panic!("Expected an impl definition for a trait in scope")
                    }
                    impl_items.push(impl_item_);
                }
                syn::Item::Impl(_) => {
                    panic!("Expected an impl definition for \"{}\"", STRUCT_NAME)
                }
                _ => panic!("Expected a struct definition, a use statement, or an impl definition"),
            }
        }

        _enum = match &input.items.last().unwrap() {
            syn::Item::Enum(enum_item) => (
                enum_item,
                &enum_item.attrs,
                &enum_item.vis,
                &enum_item.generics,
            ),
            _ => panic!("Expected an enum definition as the third item."),
        };
    } else if input.items.len() == 2 {
        trait_items.push(match &input.items[0] {
            syn::Item::Trait(trait_item) => trait_item,
            _ => panic!("Expected a trait definition as the first item."),
        });

        _enum = match &input.items[1] {
            syn::Item::Enum(enum_item) => (
                enum_item,
                &enum_item.attrs,
                &enum_item.vis,
                &enum_item.generics,
            ),
            _ => panic!("Expected an enum definition as the last item."),
        };
    } else {
        panic!("Expected a trait definition followed by an optional list of (a unit struct definition for defining struct attrs, a list impl definition for automatically implementing the traits and use definition(s) for replacing the generated structs in any order), and lastly an enum definition.");
    }

    let (enum_item, enum_attrs, enum_vis, enum_generics) = _enum;

    // Map each enum variant to a struct with the same name, containing the variant's fields. If the variant's fields are named, the struct's fields are named the same. If the variant's fields are unnamed, the struct's fields unnamed.
    let structs = enum_item.variants.iter().flat_map(|variant| {
        let variant_name = &variant.ident;

        if use_items
            .iter()
            .cloned()
            .map(|path| path.segments.last().unwrap().ident.clone())
            .any(|ident| &ident == variant_name)
        {
            return None;
        }

        let impl_items = impl_items.iter().cloned().map(
            |syn::ItemImpl {
                 attrs,
                 items,
                 trait_,
                 ..
             }| {
                let syn::Generics { params, .. } = enum_generics.clone();

                let (_, path, _) = trait_.as_ref().unwrap();

                quote::quote! {
                    #(#attrs)*
                    impl<#params> #path for #variant_name #enum_generics {
                        #(#items)*
                    }
                }
            },
        );

        Some(match &variant.fields {
            syn::Fields::Named(fields) => quote::quote! {
                #(#struct_attrs)*
                #enum_vis struct #variant_name #enum_generics #fields
                #(#impl_items)*
            },
            syn::Fields::Unnamed(fields) => quote::quote! {
                #(#struct_attrs)*
                #enum_vis struct #variant_name #enum_generics #fields;
                #(#impl_items)*
            },
            syn::Fields::Unit => quote::quote! {
                #(#struct_attrs)*
                #enum_vis struct #variant_name #enum_generics;
                #(#impl_items)*
            },
        })
    });

    // Map each enum variant to a variant with a single unnamed field, the struct with the same name.
    let variants = enum_item.variants.iter().map(|variant| {
        let variant_name = &variant.ident;
        let variant_struct_path = use_items
            .iter()
            .cloned()
            .find(|path| &path.segments.last().unwrap().ident == variant_name)
            .unwrap_or(variant_name.clone().into());
        quote::quote! {
            #variant_name(#variant_struct_path)
        }
    });

    let variant_idents = enum_item.variants.iter().map(|variant| &variant.ident);

    let variant_struct_paths = enum_item.variants.iter().map(|variant| {
        let variant_name = &variant.ident;

        use_items
            .iter()
            .cloned()
            .find(|path| &path.segments.last().unwrap().ident == variant_name)
            .unwrap_or(variant_name.clone().into())
    });

    let enum_name = &enum_item.ident;

    let trait_impls = trait_items.iter().map(|trait_item| {
        // Implement the trait for the enum. For each trait method, match on the enum variant and call the method on the underlying struct.
        let trait_methods = trait_item.items.iter().map(|item| {
            let variant_idents = variant_idents.clone();
            match item {
                syn::TraitItem::Fn(method) => {
                    let method_name = &method.sig.ident;
                    let method_inputs = &method.sig.inputs;
                    let method_attrs = &method.attrs;

                    // Remove the self parameter from the method inputs.
                    let method_inputs_self_and_types_removed = method_inputs.clone().into_iter().filter_map(|input| {
                        match input {
                            syn::FnArg::Receiver(_) => None,
                            syn::FnArg::Typed(pat_type) => Some(syn::FnArg::Typed(pat_type.clone())),
                        }
                    }).collect::<Punctuated<FnArg, Token![,]>>();
                    // Get the identifier only of each method input, removing the type.
                    let method_inputs_self_and_types_removed: Punctuated<syn::Ident, Token![,]> = method_inputs_self_and_types_removed.clone().into_iter().map(|input| {
                        match input {
                            syn::FnArg::Typed(pat_type) => {
                                match *pat_type.pat {
                                    syn::Pat::Ident(pat_ident) => pat_ident.ident,
                                    _ => panic!("Expected a Pat::Ident."),
                                }
                            }
                            _ => panic!("Expected a FnArg::Typed."),
                        }
                    }).collect::<Punctuated<syn::Ident, Token![,]>>();

                    let method_output = &method.sig.output;
                    let method_body = match method_output {
                        syn::ReturnType::Default => quote::quote! {
                        match self {
                            #(#enum_name::#variant_idents(inner) => inner.#method_name(#method_inputs_self_and_types_removed),)*
                        }
                    },
                        syn::ReturnType::Type(_, _) => quote::quote! {
                        match self {
                            #(#enum_name::#variant_idents(inner) => inner.#method_name(#method_inputs_self_and_types_removed),)*
                        }
                    },
                    };
                    quote::quote! {
                    #(#method_attrs)*
                    fn #method_name(#method_inputs) #method_output {
                        #method_body
                    }
                }
                }
                _ => panic!("Expected a trait method."),
            }
        });

        let trait_name = &trait_item.ident;

        quote::quote! {
            impl #trait_name for #enum_name {
                #(#trait_methods)*
            }
        }
    });

    // Implement From and Into for each enum variant/struct pair.
    let from_impls = enum_item.variants.iter().zip(variant_struct_paths.clone()).map(
        |(variant, variant_struct_path)| {
            let variant_name = &variant.ident;
            let variant_name_lower = syn::Ident::new(
                &variant_name.to_string().to_lowercase(),
                variant_name.span(),
            );
            let struct_name = &variant_struct_path;
            quote::quote! {
                impl From<#struct_name> for #enum_name {
                    fn from(#variant_name_lower: #struct_name) -> Self {
                        #enum_name::#variant_name(#variant_name_lower)
                    }
                }
            }
        },
    );

    let into_impls = enum_item.variants.iter().zip(variant_struct_paths).map(|(variant, variant_struct_path)| {
        let variant_name = &variant.ident;
        // Make variant_name all lowercase.
        let variant_name_lower = syn::Ident::new(&variant_name.to_string().to_lowercase(), variant_name.span());
        let struct_name = &variant_struct_path;
        quote::quote! {
            impl Into<#struct_name> for #enum_name {
                fn into(self) -> #struct_name {
                    match self {
                        #enum_name::#variant_name(#variant_name_lower) => #variant_name_lower,
                        _ => panic!("Tried to convert a {} into a {} but the enum variant was not {}", stringify!(#enum_name), stringify!(#struct_name), stringify!(#variant_name)),
                    }
                }
            }
        }
    });

    // Generate a declarative macro that is named the lowercase of the enum name. It is the same as vec!, but automatically calls .into() on each element.
    let declarative_macro_name =
        syn::Ident::new(&enum_name.to_string().to_lowercase(), enum_name.span());
    let declarative_macro = quote::quote! {
        macro_rules! #declarative_macro_name {
            ($($x:expr),*) => (vec![$($x.into()),*]);
        }
    };

    // Generate the output.
    let output = quote::quote! {
        #(#trait_items)*

        #(#structs)*

        #(#enum_attrs)*
        #enum_vis enum #enum_name {
            #(#variants),*
        }

        #(#trait_impls)*

        #(#from_impls)*
        #(#into_impls)*

        #declarative_macro
    };

    output.into()
}
