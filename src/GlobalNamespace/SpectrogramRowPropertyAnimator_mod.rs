use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpectrogramRowPropertyAnimator")]
cordl_type! {
    #[il2cpp("", "SpectrogramRowPropertyAnimator", feature = "SpectrogramRowPropertyAnimator")]
    class SpectrogramRowPropertyAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _dataIndex: i32,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _multiplier: f32,
            pub _animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub propertyId: i32,
            pub _isInitialized: bool,
            pub _spectrogramValue: f32,
            pub _spectrogramData: __il::Gc<crate::GlobalNamespace::BasicSpectrogramData>,
        }
        methods {
            inst fn Awake();
            inst fn LazyInit();
            ctor fn New();
            inst fn SetMultiplier(value: f32);
            virtual(4) fn SetProperty();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
