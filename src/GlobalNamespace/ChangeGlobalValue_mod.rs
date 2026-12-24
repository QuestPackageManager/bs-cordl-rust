use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ChangeGlobalValue")]
cordl_type! {
    #[il2cpp("", "ChangeGlobalValue", feature = "ChangeGlobalValue")]
    class ChangeGlobalValue: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _floatValues: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ChangeGlobalValue_ShaderValue_1<f32>>>,
            pub _colorValues: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ChangeGlobalValue_ShaderValue_1<crate::UnityEngine::Color>>>,
        }
        types {
            #[cfg(feature = "ChangeGlobalValue+ShaderValue_1")]
            pub ShaderValue_1<T> = crate::GlobalNamespace::ChangeGlobalValue_ShaderValue_1<T>;
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ChangeGlobalValue+ShaderValue_1")]
cordl_type! {
    #[il2cpp("", "ChangeGlobalValue/ShaderValue`1", feature = "ChangeGlobalValue+ShaderValue_1")]
    struct ChangeGlobalValue_ShaderValue_1<T> {
        fields {
            pub key: __il::Gc<__il::Il2CppString>,
            pub value: T,
        }
    }
}
