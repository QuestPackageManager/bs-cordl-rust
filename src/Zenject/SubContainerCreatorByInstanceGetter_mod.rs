use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByInstanceGetter")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByInstanceGetter", feature = "Zenject+SubContainerCreatorByInstanceGetter")]
    class SubContainerCreatorByInstanceGetter: __il::Il2CppObject {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _subcontainerGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::Zenject::DiContainer>>>,
        }
        methods {
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(subcontainerGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::Zenject::DiContainer>>>);
            inst fn _ctor(subcontainerGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::Zenject::DiContainer>>>) = ".ctor";
        }
    }
}
