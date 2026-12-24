use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+SaveLanguagePreference")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "SaveLanguagePreference", feature = "BGLib+Polyglot+SaveLanguagePreference")]
    class SaveLanguagePreference: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::BGLib::Polyglot::ILocalize,
        }
        fields {
            pub preferenceKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn OnLocalize(localization: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
