use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+FloorLightStreakTileEffect")]
cordl_type! {
    #[il2cpp("Ice", "FloorLightStreakTileEffect", feature = "Ice+FloorLightStreakTileEffect")]
    class FloorLightStreakTileEffect: crate::GlobalNamespace::AbstractPoolContainer, marker = UnityObject {
        fields {
            pub _stayOnTileDuration: f32,
            pub _floorLightTilesGrid: __il::Gc<crate::Ice::FloorLightTilesGrid>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _elementsPool: __il::Gc<crate::GlobalNamespace::SimpleMemoryPool_1<__il::Gc<crate::Ice::FloorLightStreakTileEffect_Element>>>,
        }
        consts {
            kFadeInDuration: f32 = 0.1f32;
            kFadeOutDuration: f32 = 0.4f32;
        }
        types {
            #[cfg(feature = "Ice+FloorLightStreakTileEffect+Element")]
            pub Element = crate::Ice::FloorLightStreakTileEffect_Element;
        }
        methods {
            inst fn CreateNewElement() -> __il::Gc<crate::Ice::FloorLightStreakTileEffect_Element>;
            virtual(4) fn DespawnAll();
            inst fn HandleElementDidMoveToNextTile(element: __il::Gc<crate::Ice::FloorLightStreakTileEffect_Element>);
            ctor fn New();
            inst fn SpawnEffect(x: i32, color: crate::UnityEngine::Color);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Ice+FloorLightStreakTileEffect+Element")]
cordl_type! {
    #[il2cpp("Ice", "FloorLightStreakTileEffect/Element", feature = "Ice+FloorLightStreakTileEffect+Element")]
    class FloorLightStreakTileEffect_Element: __il::Il2CppObject {
        fields {
            pub didMoveToNextTile: __il::Gc<crate::System::Action_1<__il::Gc<crate::Ice::FloorLightStreakTileEffect_Element>>>,
            pub _currentTileY: i32,
            pub _lineIndex: i32,
            pub _nextTileRemainingTime: f32,
            pub _stayOnTileDuration: f32,
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            inst fn ManualUpdate(deltaTime: f32);
            ctor fn New();
            inst fn Setup(color: crate::UnityEngine::Color, lineIndex: i32, stayOnTileDuration: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_currentTileY() -> i32;
            inst fn get_lineIndex() -> i32;
        }
    }
}
