use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockControllerRandomValueSetter")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockControllerRandomValueSetter", feature = "MaterialPropertyBlockControllerRandomValueSetter")]
    class MaterialPropertyBlockControllerRandomValueSetter: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _min: f32,
            pub _max: f32,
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
