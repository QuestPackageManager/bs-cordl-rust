use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindSignalToBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "BindSignalToBinder`1", feature = "Zenject+BindSignalToBinder_1")]
    class BindSignalToBinder_1<TSignal>: __il::Il2CppObject {
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _bindStatement: __il::Gc<crate::Zenject::BindStatement>,
            pub _signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>,
        }
        methods {
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>);
            inst fn ToMethod_Action1(callback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::Zenject::SignalCopyBinder> = "ToMethod";
            inst fn ToMethod_Action_1_0(callback: __il::Gc<crate::System::Action_1<TSignal>>) -> __il::Gc<crate::Zenject::SignalCopyBinder> = "ToMethod";
            inst fn ToMethod_Action_2_2<TObject>(handler: __il::Gc<crate::System::Action_2<TObject, TSignal>>) -> __il::Gc<crate::Zenject::BindSignalFromBinder_2<TObject, TSignal>> = "ToMethod";
            inst fn ToMethod_Func_2_3<TObject>(handlerGetter: __il::Gc<crate::System::Func_2<TObject, __il::Gc<crate::System::Action>>>) -> __il::Gc<crate::Zenject::BindSignalFromBinder_2<TObject, TSignal>> = "ToMethod";
            inst fn ToMethod_Func_2_4<TObject>(handlerGetter: __il::Gc<crate::System::Func_2<TObject, __il::Gc<crate::System::Action_1<TSignal>>>>) -> __il::Gc<crate::Zenject::BindSignalFromBinder_2<TObject, TSignal>> = "ToMethod";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>) = ".ctor";
            inst fn get_SignalBindInfo() -> __il::Gc<crate::Zenject::SignalBindingBindInfo>;
        }
    }
}
