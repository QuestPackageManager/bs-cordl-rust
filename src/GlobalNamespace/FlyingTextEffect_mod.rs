use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingTextEffect")]
cordl_type! {
    #[il2cpp("", "FlyingTextEffect", feature = "FlyingTextEffect")]
    class FlyingTextEffect: crate::GlobalNamespace::FlyingObjectEffect, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _fadeAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _color: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "FlyingTextEffect+Pool")]
            pub Pool = crate::GlobalNamespace::FlyingTextEffect_Pool;
        }
        methods {
            inst fn InitAndPresent(text: __il::Gc<__il::Il2CppString>, duration: f32, targetPos: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, color: crate::UnityEngine::Color, fontSize: f32, shake: bool);
            virtual(4) fn ManualUpdate(t: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FlyingTextEffect+Pool")]
cordl_type! {
    #[il2cpp("", "FlyingTextEffect/Pool", feature = "FlyingTextEffect+Pool")]
    class FlyingTextEffect_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::FlyingTextEffect>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
