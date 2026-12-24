use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CountdownElementController")]
cordl_type! {
    #[il2cpp("", "CountdownElementController", feature = "CountdownElementController")]
    class CountdownElementController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _animation: __il::Gc<crate::UnityEngine::Animation>,
        }
        methods {
            ctor fn New();
            inst fn SetTextAndRunAnimation(text: __il::Gc<__il::Il2CppString>);
            inst fn StopAndHide();
            inst fn _ctor() = ".ctor";
        }
    }
}
