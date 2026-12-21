use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AppInit+MetaApiUserAgentLocaleUpdater")]
cordl_type! {
    #[il2cpp("BeatSaber.AppInit", "MetaApiUserAgentLocaleUpdater", feature = "BeatSaber+AppInit+MetaApiUserAgentLocaleUpdater")]
    class MetaApiUserAgentLocaleUpdater: __il::Il2CppObject {
        implements {
            crate::BGLib::Polyglot::ILocalize,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _metaApiUserAgentProvider: __il::Gc<crate::BeatSaber::AppInit::MetaApiUserAgentProvider>,
            pub _localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>,
        }
        methods {
            inst fn Dispose();
            inst fn Initialize();
            ctor fn New();
            inst fn OnLocalize(localization: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
