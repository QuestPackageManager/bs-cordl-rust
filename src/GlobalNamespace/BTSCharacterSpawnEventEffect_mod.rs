use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacterSpawnEventEffect")]
cordl_type! {
    #[il2cpp("", "BTSCharacterSpawnEventEffect", feature = "BTSCharacterSpawnEventEffect")]
    class BTSCharacterSpawnEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animationStartAheadTime: f32,
            pub _btsCharacterDataModel: __il::Gc<crate::GlobalNamespace::BTSCharacterDataModel>,
            pub _characterWrapper: __il::Gc<crate::UnityEngine::Transform>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub startCharacterAnimationEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BTSCharacter>>>,
            pub _idsToCharacterPrefabsDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::BTSCharacter>>>,
            pub _idsToCharactersDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::BTSCharacter>>>,
            pub _idsToAnimationClipsDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::AnimationClip>>>,
            pub _isInitialized: bool,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _asyncOperationHandles: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
        }
        consts {
            kCharacterDisplayEventType: crate::GlobalNamespace::BasicBeatmapEventType = <crate::GlobalNamespace::BasicBeatmapEventType>::Special0;
        }
        methods {
            inst fn CleanupAddressables();
            static fn GetCharacterWithAnimationClip(charDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::BTSCharacter>>>, animDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::AnimationClip>>>, prefabId: i32, animationId: i32) -> __il::Gc<crate::System::Tuple_2<__il::Gc<crate::GlobalNamespace::BTSCharacter>, __il::Gc<crate::UnityEngine::AnimationClip>>>;
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn LoadAddressables();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_startCharacterAnimationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BTSCharacter>>>);
            inst fn get_isInitialized() -> bool;
            inst fn remove_startCharacterAnimationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BTSCharacter>>>);
        }
    }
}
