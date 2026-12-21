use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultGroupManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultGroupManager", feature = "UnityEngine+UIElements+DefaultGroupManager")]
    class DefaultGroupManager: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IGroupManager,
        }
        fields {
            pub m_GroupOptions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>>>,
            pub m_SelectedOption: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>,
            pub m_GroupBox: __il::Gc<crate::UnityEngine::UIElements::IGroupBox>,
        }
        methods {
            inst fn Init(groupBox: __il::Gc<crate::UnityEngine::UIElements::IGroupBox>);
            ctor fn New();
            inst fn OnOptionSelectionChanged(selectedOption: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
            inst fn RegisterOption(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
            inst fn UnregisterOption(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
            inst fn _ctor() = ".ctor";
        }
    }
}
