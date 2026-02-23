use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields};

#[proc_macro_derive(MySerde)]
pub fn my_serde_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => fields.named,
            _ => panic!("Only named fields supported"),
        },
        _ => panic!("Only structs supported"),
    };

    let serialize_fields = fields.iter().map(|f| {
        let name = &f.ident;
        quote! {
            v.extend_from_slice(&self.#name.to_be_bytes());
        }
    });

    let deserialize_fields = fields.iter().enumerate().map(|(i, f)| {
        let name = &f.ident;
        let start = i * 4;
        // let end = start + 4;

        quote! {
            #name: u32::from_be_bytes([
                data[#start],
                data[#start + 1],
                data[#start + 2],
                data[#start + 3],
            ])
        }
    });

    let field_count = fields.len();
    let required_bytes = field_count * 4;

    let expanded = quote! {
        impl Serialize for #name {
            fn serialize(&self) -> Vec<u8> {
                let mut v = vec![];
                #(#serialize_fields)*
                v
            }
        }

        impl Deserialize for #name {
            fn deserialize(data: &[u8]) -> Result<Self, std::fmt::Error> {
                if data.len() < #required_bytes {
                    return Err(std::fmt::Error);
                }

                Ok(Self {
                    #(#deserialize_fields),*
                })
            }
        }
    };

    TokenStream::from(expanded)
}