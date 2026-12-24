use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+Avatar")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "Avatar", feature = "BeatSaber+AvatarCore+Avatar")]
    class Avatar: crate::UnityEngine::MonoBehaviour, contract = Avatar_Methods, marker = UnityObject {
        fields {
            pub visualDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarVisualDataProvider>,
            pub poseDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseDataProvider>,
            pub optionalDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            abstract(5) fn SetLightColor(lightColor: crate::UnityEngine::Color);
            inst fn SetOptionalDataProvider(optionalDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>);
            inst fn SetPoseDataProvider(poseDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseDataProvider>);
            inst fn SetVisualDataProvider(visualDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarVisualDataProvider>);
            inst fn UpdateAvatarFromOptionalDataList(optionalData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
            inst fn UpdateAvatarFromOptionalData_OptionalAvatarData0(data: crate::BeatSaber::AvatarCore::OptionalAvatarData) = "UpdateAvatarFromOptionalData";
            abstract(8) fn UpdateAvatarFromOptionalData_i64_1(data: crate::BeatSaber::AvatarCore::OptionalAvatarData, playbackDelayMs: i64) = "UpdateAvatarFromOptionalData";
            abstract(6) fn UpdateAvatarFromPose(currentPose: crate::BeatSaber::AvatarCore::AvatarPoseData);
            abstract(7) fn UpdateAvatarFromVisualData(visualData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_bodyCenterWorldPosition() -> crate::UnityEngine::Vector3;
        }
    }
}
