use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandaloneGraphicSettingsViewController")]
cordl_type! {
    #[il2cpp("", "StandaloneGraphicSettingsViewController", feature = "StandaloneGraphicSettingsViewController")]
    class StandaloneGraphicSettingsViewController: crate::GlobalNamespace::GraphicSettingsViewController, marker = UnityObject {
        fields {
            pub _antiAliasingLevel: __il::Gc<crate::GlobalNamespace::NamedIntListSettingsController>,
            pub _vrRenderingScale: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _fullscreen: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _shockwaveMaxParticles: __il::Gc<crate::GlobalNamespace::NamedIntListSettingsController>,
            pub _smoke: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _screenDisplacementEffects: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _mainEffect: __il::Gc<crate::GlobalNamespace::PresetsSettingsController>,
            pub _mirror: __il::Gc<crate::GlobalNamespace::PresetsSettingsController>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAntiAliasingLevelChanged(newValue: i32);
            inst fn HandleFullscreenToggled(newValue: bool);
            inst fn HandleMainEffectChanged(newValue: i32);
            inst fn HandleMirrorChanged(newValue: i32);
            inst fn HandleScreenDisplacementToggled(newValue: bool);
            inst fn HandleShockwaveMaxParticlesChanged(newValue: i32);
            inst fn HandleSmokeToggled(newValue: bool);
            inst fn HandleVrRenderingScaleChanged(_cordl__: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, newValue: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
