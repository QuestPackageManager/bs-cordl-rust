use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AbstractAdapterInstallerSO")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AbstractAdapterInstallerSO", feature = "BeatSaber+AvatarCore+AbstractAdapterInstallerSO")]
    class AbstractAdapterInstallerSO: crate::Zenject::ScriptableObjectInstaller, contract = AbstractAdapterInstallerSO_Methods, marker = UnityObject {
        methods {
            abstract(7) fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
