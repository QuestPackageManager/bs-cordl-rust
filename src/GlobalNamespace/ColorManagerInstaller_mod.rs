use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorManagerInstaller")]
cordl_type! {
    #[il2cpp("", "ColorManagerInstaller", feature = "ColorManagerInstaller")]
    class ColorManagerInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _menuColorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
