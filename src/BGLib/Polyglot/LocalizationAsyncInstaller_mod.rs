use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizationAsyncInstaller")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizationAsyncInstaller", feature = "BGLib+Polyglot+LocalizationAsyncInstaller")]
    class LocalizationAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::UnityEngine::TextAsset>>, marker = UnityObject {
        fields {
            pub _mainPolyglotAsset: __il::Gc<crate::BGLib::Polyglot::Localization>,
            pub _inputFiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>,
        }
        consts {
            kLocalizationContentLabel: &'static str = "LocalizationContent";
        }
        methods {
            virtual(9) fn InstallBindings();
            static fn LoadLocalizationAssetsSync() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>;
            virtual(13) fn LoadResourcesBeforeInstall(assets: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::TextAsset>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            static fn LocalizationContentToAsset(content: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::TextAsset>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
