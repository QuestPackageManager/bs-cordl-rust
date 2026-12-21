use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InspectorNameAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "InspectorNameAttribute", feature = "UnityEngine+InspectorNameAttribute")]
    class InspectorNameAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub displayName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(displayName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(displayName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
