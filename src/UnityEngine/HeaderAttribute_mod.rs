use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HeaderAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "HeaderAttribute", feature = "UnityEngine+HeaderAttribute")]
    class HeaderAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub header: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(header: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(header: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
