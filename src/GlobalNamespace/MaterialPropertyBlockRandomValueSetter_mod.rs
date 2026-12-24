use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockRandomValueSetter")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockRandomValueSetter", feature = "MaterialPropertyBlockRandomValueSetter")]
    class MaterialPropertyBlockRandomValueSetter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _minValue: f32,
            pub _maxValue: f32,
            pub _materialPropertyBlocks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MaterialPropertyBlock>>>,
            pub _propertyId: i32,
        }
        methods {
            inst fn ApplyParams();
            ctor fn New();
            inst fn OnValidate();
            inst fn RefreshPropertyId();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
