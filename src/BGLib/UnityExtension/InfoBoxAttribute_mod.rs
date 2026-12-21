use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+InfoBoxAttribute")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "InfoBoxAttribute", feature = "BGLib+UnityExtension+InfoBoxAttribute")]
    class InfoBoxAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub info: __il::Gc<__il::Il2CppString>,
            pub messageType: crate::BGLib::UnityExtension::InfoBoxAttribute_Type,
        }
        types {
            #[cfg(feature = "BGLib+UnityExtension+InfoBoxAttribute+Type")]
            pub Type = crate::BGLib::UnityExtension::InfoBoxAttribute_Type;
        }
        methods {
            ctor fn New(info: __il::Gc<__il::Il2CppString>, messageType: crate::BGLib::UnityExtension::InfoBoxAttribute_Type);
            inst fn _ctor(info: __il::Gc<__il::Il2CppString>, messageType: crate::BGLib::UnityExtension::InfoBoxAttribute_Type) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+InfoBoxAttribute+Type")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "InfoBoxAttribute/Type")]
    enum InfoBoxAttribute_Type: i32 {
        Error = 3i32,
        Info = 1i32,
        None = 0i32,
        Warning = 2i32,
    }
}
