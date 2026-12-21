use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DroppedFramesLabel")]
cordl_type! {
    #[il2cpp("", "DroppedFramesLabel", feature = "DroppedFramesLabel")]
    class DroppedFramesLabel: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _expectedFrameRate: i32,
            pub _resetInterval: i32,
            pub _totalNumberOfDroppedFrames: i32,
            pub _syncedFrameTime: f32,
            pub _intervalTime: f32,
            pub _maxFrameTimeInInterval: f32,
            pub _frameCountInInterval: i32,
        }
        methods {
            ctor fn New();
            inst fn RefreshText();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
