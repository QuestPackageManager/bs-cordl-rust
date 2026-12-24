use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+BeatAvatarVisualController")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "BeatAvatarVisualController", feature = "BeatSaber+BeatAvatarSDK+BeatAvatarVisualController")]
    class BeatAvatarVisualController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _headTopMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _glassesMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _facialHairMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _leftHandsHairMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _rightHandsHairMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _eyesSprite: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _mouthSprite: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _bodyMeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _headTopPropertyBlockColorSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::MulticolorAvatarPartPropertyBlockSetter>,
            pub _glassesPropertyBlockColorSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPropertyBlockColorSetter>,
            pub _facialHairPropertyBlockColorSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPropertyBlockColorSetter>,
            pub _skinPropertyBlockColorSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPropertyBlockColorSetter>,
            pub _clothesPropertyBlockSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::MulticolorAvatarPartPropertyBlockSetter>,
            pub _leftHandPropertyBlockSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::MulticolorAvatarPartPropertyBlockSetter>,
            pub _rightHandPropertyBlockSetter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::MulticolorAvatarPartPropertyBlockSetter>,
            pub _avatarPartsModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModel>,
            pub _avatarPartHighlightSetters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BeatSaber::BeatAvatarSDK::AvatarPart, __il::Gc<crate::BeatSaber::BeatAvatarSDK::BeatAvatarVisualController_HighlighterDelegate>>>,
            pub _lightColor: crate::UnityEngine::Color,
            pub _avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>,
            pub _currentHighlighter: __il::Gc<crate::BeatSaber::BeatAvatarSDK::BeatAvatarVisualController_HighlighterDelegate>,
        }
        types {
            #[cfg(feature = "BeatSaber+BeatAvatarSDK+BeatAvatarVisualController+HighlighterDelegate")]
            pub HighlighterDelegate = crate::BeatSaber::BeatAvatarSDK::BeatAvatarVisualController_HighlighterDelegate;
        }
        methods {
            inst fn Awake();
            inst fn DisableEditedPartHighlight();
            inst fn HighlightEditedPart(editPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart, uvSegment: i32);
            ctor fn New();
            inst fn SetHandsHighlight(highlighted: bool, uvSegment: i32);
            inst fn SetLightColor(color: crate::UnityEngine::Color);
            inst fn UpdateAvatarColors();
            inst fn UpdateAvatarVisual(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarSDK+BeatAvatarVisualController+HighlighterDelegate"
)]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "BeatAvatarVisualController/HighlighterDelegate", feature = "BeatSaber+BeatAvatarSDK+BeatAvatarVisualController+HighlighterDelegate")]
    class BeatAvatarVisualController_HighlighterDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(highlighted: bool, uvSegmentNumber: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(highlighted: bool, uvSegmentNumber: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
