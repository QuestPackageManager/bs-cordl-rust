use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineCreateUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineCreateUtilities", feature = "UnityEngine+Timeline+TimelineCreateUtilities")]
    class TimelineCreateUtilities: __il::Il2CppObject {
        methods {
            static fn CreateAnimationClipForTrack(name: __il::Gc<__il::Il2CppString>, track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, isLegacy: bool) -> __il::Gc<crate::UnityEngine::AnimationClip>;
            static fn GenerateUniqueActorName(tracks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn RemoveAssetFromObject(childAsset: __il::Gc<crate::UnityEngine::Object>, masterAsset: __il::Gc<crate::UnityEngine::Object>);
            static fn SaveAssetIntoObject(childAsset: __il::Gc<crate::UnityEngine::Object>, masterAsset: __il::Gc<crate::UnityEngine::Object>);
            static fn ValidateParentTrack(parent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, childType: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}
