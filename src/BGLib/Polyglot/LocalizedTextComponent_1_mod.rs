use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizedTextComponent_1")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizedTextComponent`1", feature = "BGLib+Polyglot+LocalizedTextComponent_1")]
    class LocalizedTextComponent_1<T>: crate::UnityEngine::MonoBehaviour, contract = LocalizedTextComponent_1_Methods, marker = UnityObject {
        implements {
            crate::BGLib::Polyglot::ILocalize,
        }
        fields {
            pub localizedComponent: T,
            pub maintainTextAlignment: bool,
            pub key: __il::Gc<__il::Il2CppString>,
            pub parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn ClearParameters();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnLocalize(localization: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
            abstract(5) fn SetText(component: T, value: __il::Gc<__il::Il2CppString>);
            inst fn Start();
            abstract(6) fn UpdateAlignment(component: T, direction: crate::BGLib::Polyglot::LanguageDirection);
            inst fn _ctor() = ".ctor";
            inst fn get_Key() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MaintainTextAlignment() -> bool;
            inst fn get_Parameters() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn set_Key(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
