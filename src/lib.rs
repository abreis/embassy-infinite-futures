use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{LitInt, parse_macro_input};

#[proc_macro]
pub fn generate_select(input: TokenStream) -> TokenStream {
    let n_literal = parse_macro_input!(input as LitInt);
    let n = n_literal.base10_parse::<usize>().unwrap();

    let select_name = format_ident!("select{}", n);
    let enum_name = format_ident!("Either{}", n);
    let struct_name = format_ident!("Select{}", n);

    let generics: Vec<_> = (1..=n).map(|i| format_ident!("T{}", i)).collect();
    let field_names: Vec<_> = (1..=n).map(|i| format_ident!("fut{}", i)).collect();
    let variant_names: Vec<_> = (1..=n).map(|i| format_ident!("Future{}", i)).collect();

    let doc_enum = format!(" Result for [`{}`].", select_name);
    let doc_fn = format!(" Same as [`select`], but with {} futures.", n);
    let doc_struct = format!(" Future for the [`{}`] function.", select_name);

    let output = quote! {
        #[doc = #doc_enum]
        #[derive(Debug, Clone)]
        pub enum #enum_name< #(#generics),* > {
            #(
                #variant_names(#generics),
            )*
        }

        #[doc = #doc_fn]
        pub fn #select_name< #(#generics),* >( #(#field_names: #generics),* ) -> #struct_name< #(#generics),* >
        where
            #( #generics: core::future::Future, )*
        {
            #struct_name { #(#field_names),* }
        }

        #[doc = #doc_struct]
        #[derive(Debug)]
        #[must_use = "futures do nothing unless you `.await` or poll them"]
        pub struct #struct_name< #(#generics),* > {
            #(
                #field_names: #generics,
            )*
        }

        impl< #(#generics),* > core::future::Future for #struct_name< #(#generics),* >
        where
            #( #generics: core::future::Future, )*
        {
            type Output = #enum_name< #(#generics::Output),* >;

            fn poll(self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<Self::Output> {
                // Safety: we are projecting pin to the fields, which is safe if the struct is pinned.
                // We use unchecked because we don't have pin-project here.
                let this = unsafe { self.get_unchecked_mut() };
                #(
                    let #field_names = unsafe { core::pin::Pin::new_unchecked(&mut this.#field_names) };
                    if let core::task::Poll::Ready(x) = #field_names.poll(cx) {
                        return core::task::Poll::Ready(#enum_name::#variant_names(x));
                    }
                )*
                core::task::Poll::Pending
            }
        }
    };

    output.into()
}
