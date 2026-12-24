use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LanguageDropdown")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LanguageDropdown", feature = "BGLib+Polyglot+LanguageDropdown")]
    class LanguageDropdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::BGLib::Polyglot::ILocalize,
        }
        fields {
            pub dropdown: __il::Gc<crate::UnityEngine::UI::Dropdown>,
        }
        methods {
            inst fn CreateDropdown();
            ctor fn New();
            inst fn OnLocalize(localization: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
            inst fn Reset();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
