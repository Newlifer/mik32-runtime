use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, ReturnType, Type, Visibility, parse_macro_input, spanned::Spanned};

/// Declares the program entry point called after runtime initialization.
///
/// The function must have the signature `[unsafe] fn() -> !`.
#[proc_macro_attribute]
pub fn entry(args: TokenStream, input: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "`#[entry]` accepts no arguments",
        )
        .into_compile_error()
        .into();
    }

    let function = parse_macro_input!(input as ItemFn);
    let signature = &function.sig;
    let valid = signature.constness.is_none()
        && signature.asyncness.is_none()
        && matches!(function.vis, Visibility::Inherited)
        && signature.abi.is_none()
        && signature.inputs.is_empty()
        && signature.generics.params.is_empty()
        && signature.generics.where_clause.is_none()
        && signature.variadic.is_none()
        && matches!(&signature.output, ReturnType::Type(_, ty) if matches!(**ty, Type::Never(_)));

    if !valid {
        return syn::Error::new(
            function.span(),
            "`#[entry]` function must have signature `[unsafe] fn() -> !`",
        )
        .into_compile_error()
        .into();
    }

    let attrs = &function.attrs;
    let unsafety = signature.unsafety;
    let body = &function.block;

    quote! {
        #[allow(non_snake_case)]
        #[unsafe(export_name = "__start_rust")]
        #(#attrs)*
        pub #unsafety fn __mik32_runtime_main() -> ! #body
    }
    .into()
}
