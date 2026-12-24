use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizedTextMesh")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizedTextMesh", feature = "BGLib+Polyglot+LocalizedTextMesh")]
    class LocalizedTextMesh: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::BGLib::Polyglot::ILocalize,
        }
        fields {
            pub text: __il::Gc<crate::UnityEngine::TextMesh>,
            pub key: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn IsAlignmentLeft(alignment: crate::UnityEngine::TextAlignment) -> bool;
            inst fn IsAlignmentRight(alignment: crate::UnityEngine::TextAlignment) -> bool;
            inst fn IsOppositeDirection(alignment: crate::UnityEngine::TextAlignment, direction: crate::BGLib::Polyglot::LanguageDirection) -> bool;
            ctor fn New();
            inst fn OnLocalize(localization: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
            inst fn Reset();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_Key() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
