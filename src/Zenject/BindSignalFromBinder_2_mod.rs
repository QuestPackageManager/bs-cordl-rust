use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindSignalFromBinder_2")]
cordl_type! {
    #[il2cpp("Zenject", "BindSignalFromBinder`2", feature = "Zenject+BindSignalFromBinder_2")]
    class BindSignalFromBinder_2<TObject, TSignal>: __il::Il2CppObject {
        fields {
            pub _bindStatement: __il::Gc<crate::Zenject::BindStatement>,
            pub _methodGetter: __il::Gc<crate::System::Func_2<TObject, __il::Gc<crate::System::Action_1<TSignal>>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>,
        }
        methods {
            inst fn From(objectBindCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<TObject>>>>) -> __il::Gc<crate::Zenject::SignalCopyBinder>;
            inst fn FromNew() -> __il::Gc<crate::Zenject::SignalCopyBinder>;
            inst fn FromResolve() -> __il::Gc<crate::Zenject::SignalCopyBinder>;
            inst fn FromResolveAll() -> __il::Gc<crate::Zenject::SignalCopyBinder>;
            ctor fn New(signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>, methodGetter: __il::Gc<crate::System::Func_2<TObject, __il::Gc<crate::System::Action_1<TSignal>>>>, container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _From_b__8_0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>> = "<From>b__8_0";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>, methodGetter: __il::Gc<crate::System::Func_2<TObject, __il::Gc<crate::System::Action_1<TSignal>>>>, container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
        }
    }
}
