use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameObjectIntSwitchEventEffect")]
cordl_type! {
    #[il2cpp("", "GameObjectIntSwitchEventEffect", feature = "GameObjectIntSwitchEventEffect")]
    class GameObjectIntSwitchEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _ignoreOnFail: bool,
            pub _defaultValue: i32,
            pub _gameObjectsValueLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameObjectIntSwitchEventEffect_GameObjectValueList>>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _valueToListMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::GameObjectIntSwitchEventEffect_GameObjectValueList>>>,
            pub _previousActiveIdx: i32,
        }
        types {
            #[cfg(feature = "GameObjectIntSwitchEventEffect+GameObjectValueList")]
            pub GameObjectValueList = crate::GlobalNamespace::GameObjectIntSwitchEventEffect_GameObjectValueList;
        }
        methods {
            inst fn HandleBasicBeatmapEventData(data: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn Initialize(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameObjectIntSwitchEventEffect+GameObjectValueList")]
cordl_type! {
    #[il2cpp("", "GameObjectIntSwitchEventEffect/GameObjectValueList", feature = "GameObjectIntSwitchEventEffect+GameObjectValueList")]
    class GameObjectIntSwitchEventEffect_GameObjectValueList: __il::Il2CppObject {
        fields {
            pub value: i32,
            pub gameObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _isActive_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn SetActive(active: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_isActive() -> bool;
            inst fn set_isActive(value: bool);
        }
    }
}
