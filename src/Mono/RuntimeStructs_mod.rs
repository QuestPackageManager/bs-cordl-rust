use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimeStructs")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeStructs", feature = "Mono+RuntimeStructs")]
    class RuntimeStructs: __il::Il2CppObject {
        types {
            #[cfg(feature = "Mono+RuntimeStructs+GPtrArray")]
            pub GPtrArray = crate::Mono::RuntimeStructs_GPtrArray;
            #[cfg(feature = "Mono+RuntimeStructs+GenericParamInfo")]
            pub GenericParamInfo = crate::Mono::RuntimeStructs_GenericParamInfo;
            #[cfg(feature = "Mono+RuntimeStructs+MonoClass")]
            pub MonoClass = crate::Mono::RuntimeStructs_MonoClass;
            #[cfg(feature = "Mono+RuntimeStructs+RemoteClass")]
            pub RemoteClass = crate::Mono::RuntimeStructs_RemoteClass;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+RuntimeStructs+GPtrArray")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeStructs/GPtrArray", feature = "Mono+RuntimeStructs+GPtrArray")]
    struct RuntimeStructs_GPtrArray {
        fields {
            pub data: __il::Gc<__il::Il2CppObject>,
            pub len: i32,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+RuntimeStructs+GenericParamInfo")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeStructs/GenericParamInfo", feature = "Mono+RuntimeStructs+GenericParamInfo")]
    struct RuntimeStructs_GenericParamInfo {
        fields {
            pub pklass: __il::Gc<__il::Il2CppObject>,
            pub name: crate::System::IntPtr,
            pub flags: u16,
            pub token: u32,
            pub constraints: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+RuntimeStructs+MonoClass")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeStructs/MonoClass", feature = "Mono+RuntimeStructs+MonoClass")]
    struct RuntimeStructs_MonoClass, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+RuntimeStructs+RemoteClass")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeStructs/RemoteClass", feature = "Mono+RuntimeStructs+RemoteClass")]
    struct RuntimeStructs_RemoteClass {
        fields {
            pub default_vtable: crate::System::IntPtr,
            pub xdomain_vtable: crate::System::IntPtr,
            pub proxy_class: __il::Gc<__il::Il2CppObject>,
            pub proxy_class_name: crate::System::IntPtr,
            pub interface_count: u32,
        }
    }
}
