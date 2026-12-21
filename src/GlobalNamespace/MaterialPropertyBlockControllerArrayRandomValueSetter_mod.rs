use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockControllerArrayRandomValueSetter")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockControllerArrayRandomValueSetter", feature = "MaterialPropertyBlockControllerArrayRandomValueSetter")]
    class MaterialPropertyBlockControllerArrayRandomValueSetter: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _min: crate::UnityEngine::Vector3,
            pub _max: crate::UnityEngine::Vector3,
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
