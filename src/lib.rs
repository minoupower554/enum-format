#![allow(unused)]
use proc_macro::TokenStream;
use quote::{quote, ToTokens};
use syn::{Error, Item, Variant, Attribute, Path, LitStr, parse_macro_input, Fields};
use proc_macro2::Ident;
use syn::meta::ParseNestedMeta;

struct FormatData {
    ident: Ident,
    debug: String,
    debug_alt: String,
    fields: Fields,
}


impl FormatData {
    fn new (ident: Ident, debug: String, debug_alt: String, fields: Fields) -> FormatData {
        Self { ident, debug, debug_alt, fields }
    }
}


fn gen_parser<'a>(string_debug: &'a mut String, string_alt: &'a mut String) -> impl syn::parse::Parser + use<'a> {
    syn::meta::parser(|meta: ParseNestedMeta| {
        if meta.path.is_ident("fmt") {
            let lit: LitStr = meta.value()?.parse()?;
            *string_debug = lit.value();
        } else if meta.path.is_ident("fmt_alt") {
            let lit: LitStr = meta.value()?.parse()?;
            *string_alt = lit.value();
        } else {
            return Err(meta.error("unknown argument"));
        }

        Ok(())
    })
}


#[proc_macro_attribute]
pub fn enum_formatter(args: TokenStream, item: TokenStream) -> TokenStream {
    let input_enum: syn::ItemEnum;
    if let Ok(input) = syn::parse::<Item>(item.clone()) {
        match input {
            Item::Enum(item_enum) => input_enum = item_enum,
            _ => return Error::new(proc_macro2::Span::call_site(), "can only apply to enum")
                .to_compile_error()
                .into(),
        }
    } else {
        if syn::parse::<Variant>(item.clone()).is_ok() { // ignore enum variants as the attribute can be applied to those for overwrites too
            return item
        }
        return Error::new(proc_macro2::Span::call_site(), "can only apply to enum")
            .to_compile_error()
            .into()
    }

    let mut debug_string = String::new();
    let mut debug_alt_string = String::new();

    let parser = gen_parser(&mut debug_string, &mut debug_alt_string);

    parse_macro_input!(args with parser);

    let mut err: Option<Error> = None;

    if debug_string.is_empty() {
        err = Some(Error::new(proc_macro2::Span::call_site(), "required argument 'fmt' missing"));
    }
    if debug_alt_string.is_empty() {
        match &mut err {
            Some(item) => item.combine(Error::new(proc_macro2::Span::call_site(), "required argument 'fmt_alt' missing")),
            None => err = Some(Error::new(proc_macro2::Span::call_site(), "required argument 'fmt_alt' missing"))
        }
        return err.unwrap().to_compile_error().into();
    }

    let enum_name = input_enum.ident.clone();

    let mut variants: Vec<FormatData> = Vec::new();

    for variant in input_enum.variants {
        let mut variant_debug_string: String = debug_string.clone(); // clone defaults
        let mut variant_debug_alt_string: String = debug_alt_string.clone();
        if let Some(attribute) = variant.attrs.iter().find(|item| item.path().is_ident("enum_formatter")) {
            let parser = gen_parser(&mut variant_debug_string, &mut variant_debug_alt_string);
            attribute.parse_args_with(parser);
        }
        variants.push(FormatData::new(variant.ident, variant_debug_string, variant_debug_alt_string, variant.fields));
    }

    let match_arms: Vec<proc_macro2::TokenStream> = variants.iter().map(|format_data: &FormatData| {
        let ident = format_data.ident.to_token_stream();
        let string = format!("{}::{}", enum_name, ident);
        match format_data.fields {
            Fields::Unit => quote! {
                #enum_name::#ident => write!(f, #string),
            },
            Fields::Named(_) => unimplemented!(),
            Fields::Unnamed(_) => unimplemented!(),
        }
    }).collect::<Vec<_>>();

    //let match_alt_arms

    let input_parsed = parse_macro_input!(item as syn::ItemEnum);

    let gen = quote! {
        #input_parsed
        impl std::fmt::Debug for #enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    #(#match_arms),*
                }
            }
        }
    };

    gen.into()
}

// $ident => write!(f, $debug_string, $($fields)*)
// all scratches assuming fmt="{:?}" and fmt_alt="{:#?}"
// Foo::A turns into `Foo::A => write!(f, "Foo::A"),`
// Foo::B(DummyStruct) turns into `Foo::B(input_data) => write!(f, "Foo::B({:?})", input_data),`
// Foo::C{foo: i32, bar: i32} turns into `Foo::C{foo, bar} => write!(f, "Foo::C(foo: {:?}, bar: {:?}", foo, bar)`