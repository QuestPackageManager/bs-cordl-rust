use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ClickButtonWithCommandArgument")]
cordl_type! {
    #[il2cpp("", "ClickButtonWithCommandArgument", feature = "ClickButtonWithCommandArgument")]
    class ClickButtonWithCommandArgument: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _argument: __il::Gc<__il::Il2CppString>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
