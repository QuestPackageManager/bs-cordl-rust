use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetGlobalShaderFloat")]
cordl_type! {
    #[il2cpp("", "SetGlobalShaderFloat", feature = "SetGlobalShaderFloat")]
    class SetGlobalShaderFloat: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _value: f32,
            pub _propertyId: i32,
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
