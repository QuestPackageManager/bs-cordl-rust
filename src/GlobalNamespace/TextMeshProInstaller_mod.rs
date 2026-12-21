use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextMeshProInstaller")]
cordl_type! {
    #[il2cpp("", "TextMeshProInstaller", feature = "TextMeshProInstaller")]
    class TextMeshProInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::TMPro::TMP_FontAsset>> {
        fields {
            pub _fontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>,
        }
        methods {
            virtual(8) fn InstallBindings();
            virtual(13) fn LoadResourcesBeforeInstall(fontAssets: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
