use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BlurredCoverImageView")]
cordl_type! {
    #[il2cpp("", "BlurredCoverImageView", feature = "BlurredCoverImageView")]
    class BlurredCoverImageView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _coverImage: __il::Gc<crate::HMUI::ImageView>,
            pub _kawaseBlurRenderer: __il::Gc<crate::GlobalNamespace::KawaseBlurRendererSO>,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _settingTextureForLevelId: __il::Gc<__il::Il2CppString>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _blurredCoverTexture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetTextureAsync(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
