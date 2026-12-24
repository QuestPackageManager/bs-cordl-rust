use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongProgressUIController")]
cordl_type! {
    #[il2cpp("", "SongProgressUIController", feature = "SongProgressUIController")]
    class SongProgressUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _slider: __il::Gc<crate::UnityEngine::UI::Slider>,
            pub _progressImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _durationMinutesText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _durationSecondsText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _progressMinutesText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _progressSecondsText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _durationRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _durationTextOffsetShort: f32,
            pub _durationTextOffsetLong: f32,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _songController: __il::Gc<crate::GlobalNamespace::SongController>,
            pub _prevMinutes: i32,
            pub _prevSeconds: i32,
            pub _stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub _progressImageRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _songLength: f32,
            pub _progressMinutesFormatString: __il::Gc<__il::Il2CppString>,
            pub _songDidFinish: bool,
        }
        methods {
            inst fn HandleSongDidFinish();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn UpdateSongProgressUIElements(minutes: i32, seconds: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
