use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionStageLockView")]
cordl_type! {
    #[il2cpp("", "MissionStageLockView", feature = "MissionStageLockView")]
    class MissionStageLockView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TMP_Text>,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _dstPosY: f32,
            pub _animationDuration: f32,
            pub _startAnimationTime: f32,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn UpdateLocalPositionY(dstPosY: f32, animated: bool, animationDuration: f32);
            inst fn UpdateStageLockText(text: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
