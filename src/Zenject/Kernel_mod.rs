use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Kernel")]
cordl_type! {
    #[il2cpp("Zenject", "Kernel", feature = "Zenject+Kernel")]
    class Kernel: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IFixedTickable,
            crate::Zenject::IInitializable,
            crate::Zenject::ILateDisposable,
            crate::Zenject::ILateTickable,
            crate::Zenject::ITickable,
        }
        fields {
            pub _tickableManager: __il::Gc<crate::Zenject::TickableManager>,
            pub _initializableManager: __il::Gc<crate::Zenject::InitializableManager>,
            pub _disposablesManager: __il::Gc<crate::Zenject::DisposableManager>,
        }
        methods {
            virtual(11) fn Dispose();
            virtual(15) fn FixedTick();
            virtual(10) fn Initialize();
            virtual(12) fn LateDispose();
            virtual(14) fn LateTick();
            ctor fn New();
            virtual(13) fn Tick();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter1(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter2(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
