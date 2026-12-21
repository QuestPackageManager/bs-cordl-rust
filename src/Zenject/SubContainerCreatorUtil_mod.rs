use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorUtil")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorUtil", feature = "Zenject+SubContainerCreatorUtil")]
    class SubContainerCreatorUtil: __il::Il2CppObject {
        methods {
            static fn ApplyBindSettings(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, subContainer: __il::Gc<crate::Zenject::DiContainer>);
        }
    }
}
