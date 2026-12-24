use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderParticleInteractionEffect")]
cordl_type! {
    #[il2cpp("", "SliderParticleInteractionEffect", feature = "SliderParticleInteractionEffect")]
    class SliderParticleInteractionEffect: crate::GlobalNamespace::SliderInteractionEffect, marker = UnityObject {
        fields {
            pub _particleSystems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _startColor: crate::UnityEngine::Color,
            pub _saber: __il::Gc<crate::GlobalNamespace::Saber>,
        }
        methods {
            virtual(6) fn EndEffect();
            ctor fn New();
            inst fn SetPSStartColor(color: crate::UnityEngine::Color);
            virtual(4) fn Start();
            virtual(5) fn StartEffect(saberInteractionParam: f32);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
