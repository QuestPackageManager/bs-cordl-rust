use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoKernel")]
cordl_type! {
    #[il2cpp("Zenject", "MonoKernel", feature = "Zenject+MonoKernel")]
    class MonoKernel: crate::UnityEngine::MonoBehaviour, contract = MonoKernel_Methods, marker = UnityObject {
        fields {
            pub _tickableManager: __il::Gc<crate::Zenject::TickableManager>,
            pub _initializableManager: __il::Gc<crate::Zenject::InitializableManager>,
            pub _disposablesManager: __il::Gc<crate::Zenject::DisposableManager>,
            pub _hasInitialized: bool,
            pub _isDestroyed: bool,
        }
        methods {
            virtual(6) fn FixedUpdate();
            inst fn Initialize();
            virtual(7) fn LateUpdate();
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(4) fn Start();
            virtual(5) fn Update();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter1(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter2(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsDestroyed() -> bool;
        }
    }
}
