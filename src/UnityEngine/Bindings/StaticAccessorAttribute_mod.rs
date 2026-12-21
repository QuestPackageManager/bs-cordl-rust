use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+StaticAccessorAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "StaticAccessorAttribute", feature = "UnityEngine+Bindings+StaticAccessorAttribute")]
    class StaticAccessorAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Type_k__BackingField: crate::UnityEngine::Bindings::StaticAccessorType,
        }
        methods {
            ctor fn New_Il2CppString0(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_StaticAccessorType1(name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::Bindings::StaticAccessorType);
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_StaticAccessorType1(name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::Bindings::StaticAccessorType) = ".ctor";
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Type(value: crate::UnityEngine::Bindings::StaticAccessorType);
        }
    }
}
