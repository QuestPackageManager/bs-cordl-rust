use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByMethod_5")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByMethod`5", feature = "Zenject+SubContainerCreatorByMethod_5")]
    class SubContainerCreatorByMethod_5<TParam1, TParam2, TParam3, TParam4, TParam5>: crate::Zenject::SubContainerCreatorByMethodBase {
        fields {
            pub _installMethod: __il::Gc<crate::System::Action_6<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5>>,
        }
        methods {
            virtual(5) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_6<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_6<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5>>) = ".ctor";
        }
    }
}
