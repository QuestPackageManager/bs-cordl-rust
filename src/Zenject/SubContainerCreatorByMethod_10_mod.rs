use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByMethod_10")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByMethod`10", feature = "Zenject+SubContainerCreatorByMethod_10")]
    class SubContainerCreatorByMethod_10<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10>: crate::Zenject::SubContainerCreatorByMethodBase {
        fields {
            pub _installMethod: __il::Gc<crate::System::Action_11<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10>>,
        }
        methods {
            virtual(5) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_11<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installMethod: __il::Gc<crate::System::Action_11<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10>>) = ".ctor";
        }
    }
}
