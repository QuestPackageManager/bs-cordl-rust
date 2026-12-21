use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+MultipartFile")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "MultipartFile", feature = "OculusStudios+GraphQL+Client+MultipartFile")]
    struct MultipartFile {
        fields {
            pub key: __il::Gc<__il::Il2CppString>,
            pub filename: __il::Gc<__il::Il2CppString>,
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub contentType: __il::Gc<__il::Il2CppString>,
        }
    }
}
