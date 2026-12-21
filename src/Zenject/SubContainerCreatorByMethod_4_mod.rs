use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByMethod_4")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByMethod`4", feature = "Zenject+SubContainerCreatorByMethod_4")]
    class SubContainerCreatorByMethod_4<TParam1, TParam2, TParam3, TParam4>: crate::Zenject::SubContainerCreatorByMethodBase {
        fields {
            pub _installMethod: __il::Gc<crate::System::Action_5<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4>>,
        }
        methods {
            virtual(5) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_5<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_5<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4>>) = ".ctor";
        }
    }
}
