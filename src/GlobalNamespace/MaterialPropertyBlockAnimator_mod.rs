use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockAnimator")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockAnimator", feature = "MaterialPropertyBlockAnimator")]
    class MaterialPropertyBlockAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _property: __il::Gc<__il::Il2CppString>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub propertyId: i32,
            pub _isInitialized: bool,
        }
        methods {
            inst fn Awake();
            inst fn LazyInit();
            ctor fn New();
            inst fn RefreshProperty();
            virtual(4) fn SetProperty();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_materialPropertyBlockController() -> __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>;
            inst fn set_materialPropertyBlockController(value: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>);
        }
    }
}
