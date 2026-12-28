use proc_macro::TokenStream as InterfaceTokenStream;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::punctuated::Punctuated;
use syn::{DeriveInput, parse_quote};

// TODO: We really need to clean up the identifier names to avoid collisions.

#[proc_macro_derive(RustState, attributes(state_root))]
pub fn derive_rust_state(token_stream: InterfaceTokenStream) -> InterfaceTokenStream {
    let DeriveInput {
        ident,
        attrs,
        data,
        generics,
        ..
    } = syn::parse(token_stream).expect("failed to parse token stream");

    let is_root = attrs
        .iter()
        .filter_map(|attribute| syn::parse::<syn::Ident>(attribute.meta.to_token_stream().into()).ok())
        .any(|ident| ident.to_string().as_str() == "state_root");

    let root_impl = is_root.then(|| impl_for_root(ident.clone(), generics.clone()));
    let inner_impl = impl_for_inner(ident, data, generics);

    quote! {
        #root_impl

        #inner_impl
    }
    .into()
}

fn impl_for_root(ident: syn::Ident, generics: syn::Generics) -> TokenStream {
    let lifetimes = generics.lifetimes().map(|lifetime| quote!(&#lifetime ())).collect::<Vec<_>>();
    let type_params = generics
        .type_params()
        .map(|type_param| {
            // TODO: Is this actually correct?
            let mut type_param_without_bounds = type_param.clone();
            type_param_without_bounds.colon_token = None;
            type_param_without_bounds.bounds = Punctuated::new();
            quote!(fn() -> #type_param_without_bounds)
        })
        .collect::<Vec<_>>();

    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();

    let mut trait_generics = generics.clone();
    trait_generics.params.push(parse_quote!('s));
    trait_generics.type_params_mut().for_each(|type_param| type_param.bounds.push(parse_quote!('s)));
    trait_generics.lifetimes_mut().for_each(|lifetime| lifetime.bounds.push(parse_quote!('s)));
    let (trait_impl_generics, trait_type_generics, _) = trait_generics.split_for_impl();

    let extension_trait_name = syn::Ident::new(&format!("{ident}RootExt"), ident.span());

    quote_spanned! { Span::mixed_site() =>
        impl #impl_generics rust_state::StateMarker for #ident #type_generics #where_clause {}

        pub trait #extension_trait_name #trait_impl_generics #where_clause {
            fn path() -> impl rust_state::Path<'s, #ident #type_generics, #ident #type_generics> {
                struct AnonymousPath #type_generics #where_clause {
                    _marker: std::marker::PhantomData<(#(#lifetimes,)* #(#type_params,)*)>,
                }

                impl #impl_generics Clone for AnonymousPath #type_generics #where_clause {
                    fn clone(&self) -> Self {
                        Self { _marker: std::marker::PhantomData }
                    }
                }

                impl #impl_generics Copy for AnonymousPath #type_generics #where_clause {}

                impl #trait_impl_generics rust_state::Path<'s, #ident #type_generics, #ident #type_generics> for AnonymousPath #type_generics #where_clause {
                    fn follow<'a>(&self, state: &'a #ident #type_generics) -> Option<&'a #ident #type_generics> where 's: 'a {
                        Some(state)
                    }

                    fn follow_mut<'a>(&self, state: &'a mut #ident #type_generics) -> Option<&'a mut #ident #type_generics> where 's: 'a {
                        Some(state)
                    }
                }

                impl #trait_impl_generics rust_state::Selector<'s, #ident #type_generics, #ident #type_generics> for AnonymousPath #type_generics #where_clause {
                    fn select<'a>(&'a self, state: &'a #ident #type_generics) -> Option<&'a #ident #type_generics> where 's: 'a {
                        Some(state)
                    }
                }

                AnonymousPath { _marker: std::marker::PhantomData }
            }
        }

        impl #trait_impl_generics #extension_trait_name #trait_type_generics for #ident #type_generics #where_clause {}
    }
}

fn impl_for_inner(ident: syn::Ident, data: syn::Data, generics: syn::Generics) -> TokenStream {
    let (_impl_generics, type_generics, _where_clause) = generics.split_for_impl();

    let lifetimes = generics.lifetimes().map(|lifetime| quote!(&#lifetime ())).collect::<Vec<_>>();
    let type_params = generics
        .type_params()
        .map(|type_param| {
            // TODO: Is this actually correct?
            let mut type_param_without_bounds = type_param.clone();
            type_param_without_bounds.colon_token = None;
            type_param_without_bounds.bounds = Punctuated::new();
            quote!(fn() -> #type_param_without_bounds)
        })
        .collect::<Vec<_>>();

    let ident_with_generics = type_generics.as_turbofish();
    let ident_with_generics = quote!(#ident #ident_with_generics);

    let mut struct_generics = generics.clone();
    struct_generics.params.push(parse_quote!(S));
    struct_generics.params.push(parse_quote!(P));
    struct_generics.params.push(parse_quote!(const SAFE: bool));
    let (struct_impl_generics, struct_type_generics, struct_where_clause) = struct_generics.split_for_impl();

    let mut struct_creation_generics = generics.clone();
    struct_creation_generics.params.push(parse_quote!(S));
    struct_creation_generics.params.push(parse_quote!(P));
    struct_creation_generics.params.push(parse_quote!(const SAFE: bool));

    let mut clone_generics = struct_generics.clone();
    let clone_where_clause = clone_generics.make_where_clause();
    clone_where_clause.predicates.push(parse_quote!(P: Copy));

    let mut path_generics = generics.clone();
    path_generics.lifetimes_mut().for_each(|lifetime| lifetime.bounds.push(parse_quote!('s)));
    path_generics.params.push(parse_quote!('s));
    path_generics.params.push(parse_quote!(S: 's));
    path_generics
        .params
        .push(parse_quote!(P: rust_state::Path<'s, S, #ident_with_generics, SAFE>));
    path_generics.params.push(parse_quote!(const SAFE: bool));
    let (path_impl_generics, _, path_where_clause) = path_generics.split_for_impl();

    let mut selector_generics = generics.clone();
    selector_generics.lifetimes_mut().for_each(|lifetime| lifetime.bounds.push(parse_quote!('s)));
    selector_generics.params.push(parse_quote!('s));
    selector_generics.params.push(parse_quote!(S: 's));
    selector_generics
        .params
        .push(parse_quote!(P: rust_state::Path<'s, S, #ident_with_generics, SAFE>));
    selector_generics.params.push(parse_quote!(const SAFE: bool));
    let (selector_impl_generics, _, selector_where_clause) = selector_generics.split_for_impl();

    let extension_trait_name = syn::Ident::new(&format!("{ident}PathExt"), ident.span());

    let mut extension_trait_methods = Vec::new();

    match data {
        syn::Data::Struct(data_struct) => match data_struct.fields {
            fields @ syn::Fields::Named(_) => {
                for field in fields.into_iter() {
                    let field_name = field.ident.as_ref().unwrap();
                    let field_type = field.ty;

                    extension_trait_methods.push(quote_spanned! { Span::mixed_site() =>
                        fn #field_name(self) -> impl rust_state::Path<'s, State, #field_type, SAFE> {
                            pub struct AnonymousPath #struct_creation_generics #struct_where_clause {
                                path: P,
                                _marker: std::marker::PhantomData<(fn() -> S, #(#lifetimes,)* #(#type_params,)*)>,
                            }

                            impl #struct_impl_generics Clone for AnonymousPath #struct_type_generics #clone_where_clause {
                                fn clone(&self) -> Self {
                                    Self {
                                        path: self.path,
                                        _marker: std::marker::PhantomData,
                                    }
                                }
                            }

                            impl #struct_impl_generics Copy for AnonymousPath #struct_type_generics #clone_where_clause {}

                            impl #struct_creation_generics !rust_state::AutoImplSelector for AnonymousPath #struct_type_generics #struct_where_clause {}

                            impl #path_impl_generics rust_state::Path<'s, S, #field_type, SAFE> for AnonymousPath #struct_type_generics #path_where_clause {
                                fn follow<'a>(&self, state: &'a S) -> Option<&'a #field_type> where 's: 'a {
                                    Some(&self.path.follow(state)?.#field_name)
                                }

                                fn follow_mut<'a>(&self, state: &'a mut S) -> Option<&'a mut #field_type> where 's: 'a {
                                    Some(&mut self.path.follow_mut(state)?.#field_name)
                                }
                            }

                            impl #selector_impl_generics rust_state::Selector<'s, S, #field_type, SAFE> for AnonymousPath #struct_type_generics #selector_where_clause {
                                fn select<'a>(&'a self, state: &'a S) -> Option<&'a #field_type> where 's: 'a {
                                    <Self as rust_state::Path<'s, S, #field_type, SAFE>>::follow(self, state)
                                }
                            }

                            AnonymousPath { path: self, _marker: std::marker::PhantomData }
                        }
                    });
                }
            }
            fields @ syn::Fields::Unnamed(_) => {
                for (index, field) in fields.into_iter().enumerate() {
                    let field_name = syn::Ident::new(&format!("_{index}"), Span::call_site());
                    let field_type = field.ty;

                    let field_index = syn::LitInt::new(&index.to_string(), Span::call_site());

                    extension_trait_methods.push(quote_spanned! { Span::mixed_site() =>
                        fn #field_name(self) -> impl rust_state::Path<'s, State, #field_type, SAFE> {
                            pub struct AnonymousPath #struct_creation_generics #struct_where_clause {
                                path: P,
                                _marker: std::marker::PhantomData<(fn() -> S, #(#lifetimes,)* #(#type_params,)*)>,
                            }

                            impl #struct_impl_generics Clone for AnonymousPath #struct_type_generics #clone_where_clause {
                                fn clone(&self) -> Self {
                                    Self {
                                        path: self.path,
                                        _marker: std::marker::PhantomData,
                                    }
                                }
                            }

                            impl #struct_impl_generics Copy for AnonymousPath #struct_type_generics #clone_where_clause {}

                            impl #struct_creation_generics !rust_state::AutoImplSelector for AnonymousPath #struct_type_generics #struct_where_clause {}

                            impl #path_impl_generics rust_state::Path<'s, S, #field_type, SAFE> for AnonymousPath #struct_type_generics #path_where_clause {
                                fn follow<'a>(&self, state: &'a S) -> Option<&'a #field_type> where 's: 'a {
                                    Some(&self.path.follow(state)?.#field_index)
                                }

                                fn follow_mut<'a>(&self, state: &'a mut S) -> Option<&'a mut #field_type> where 's: 'a {
                                    Some(&mut self.path.follow_mut(state)?.#field_index)
                                }
                            }

                            impl #selector_impl_generics rust_state::Selector<'s, S, #field_type, SAFE> for AnonymousPath #struct_type_generics #selector_where_clause {
                                fn select<'a>(&'a self, state: &'a S) -> Option<&'a #field_type> where 's: 'a {
                                    <Self as rust_state::Path<S, #field_type, SAFE>>::follow(self, state)
                                }
                            }

                            AnonymousPath { path: self, _marker: std::marker::PhantomData }
                        }
                    });
                }
            }

            syn::Fields::Unit => {}
        },
        syn::Data::Enum(_) => {
            // extension_trait_methods.push(quote_spanned! { Span::mixed_site()
            // => });
        }
        syn::Data::Union(_) => todo!(),
    }

    // let turboed_generics = add_turbo_fish(type_generics.to_token_stream());

    let mut extension_trait_generics = generics.clone();
    extension_trait_generics.lifetimes_mut().for_each(|lifetime| lifetime.bounds.push(parse_quote!('s)));
    extension_trait_generics.params.push(parse_quote!('s));
    extension_trait_generics.params.push(parse_quote!(State: 's));
    extension_trait_generics.params.push(parse_quote!(const SAFE: bool));
    let (extension_trait_impl_generics, extension_trait_type_generics, extension_trait_where_clause) =
        extension_trait_generics.split_for_impl();

    let mut extension_trait_implement_generics = generics.clone();
    extension_trait_implement_generics
        .params
        .push(parse_quote!(ImplFor: rust_state::Path<'s, State, #ident_with_generics, SAFE>));
    extension_trait_implement_generics.lifetimes_mut().for_each(|lifetime| lifetime.bounds.push(parse_quote!('s)));
    extension_trait_implement_generics.params.push(parse_quote!('s));
    extension_trait_implement_generics.params.push(parse_quote!(State: 's));
    extension_trait_implement_generics.params.push(parse_quote!(const SAFE: bool));
    let (extension_trait_implement_impl_generics, _extension_trait_implement_type_generics, extension_trait_implement_where_clause) =
        extension_trait_implement_generics.split_for_impl();

    quote_spanned! { Span::mixed_site() =>
        pub trait #extension_trait_name #extension_trait_impl_generics: rust_state::Path<'s, State, #ident_with_generics, SAFE> #extension_trait_where_clause {
            #(#extension_trait_methods)*
        }

        impl #extension_trait_implement_impl_generics #extension_trait_name #extension_trait_type_generics for ImplFor #extension_trait_implement_where_clause
            {}
    }
}
