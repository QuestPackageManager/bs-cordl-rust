use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByMethod")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByMethod", feature = "Zenject+SubContainerCreatorByMethod")]
    class SubContainerCreatorByMethod: crate::Zenject::SubContainerCreatorByMethodBase {
        fields {
            pub _installMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>,
        }
        methods {
            virtual(5) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = ".ctor";
        }
    }
}
