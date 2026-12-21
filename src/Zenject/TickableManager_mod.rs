use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+TickableManager")]
cordl_type! {
    #[il2cpp("Zenject", "TickableManager", feature = "Zenject+TickableManager")]
    class TickableManager: __il::Il2CppObject {
        fields {
            pub _tickables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ITickable>>>,
            pub _fixedTickables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IFixedTickable>>>,
            pub _lateTickables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ILateTickable>>>,
            pub _priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>,
            pub _fixedPriorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>,
            pub _latePriorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>,
            pub _updater: __il::Gc<crate::Zenject::TickablesTaskUpdater>,
            pub _fixedUpdater: __il::Gc<crate::Zenject::FixedTickablesTaskUpdater>,
            pub _lateUpdater: __il::Gc<crate::Zenject::LateTickablesTaskUpdater>,
            pub _isPaused: bool,
        }
        methods {
            inst fn AddFixed_IFixedTickable1(tickable: __il::Gc<crate::Zenject::IFixedTickable>) = "AddFixed";
            inst fn AddFixed_i32_0(tickable: __il::Gc<crate::Zenject::IFixedTickable>, priority: i32) = "AddFixed";
            inst fn AddLate_ILateTickable1(tickable: __il::Gc<crate::Zenject::ILateTickable>) = "AddLate";
            inst fn AddLate_i32_0(tickable: __il::Gc<crate::Zenject::ILateTickable>, priority: i32) = "AddLate";
            inst fn Add_ITickable1(tickable: __il::Gc<crate::Zenject::ITickable>) = "Add";
            inst fn Add_i32_0(tickable: __il::Gc<crate::Zenject::ITickable>, priority: i32) = "Add";
            inst fn FixedUpdate();
            inst fn InitFixedTickables();
            inst fn InitLateTickables();
            inst fn InitTickables();
            inst fn Initialize();
            inst fn LateUpdate();
            ctor fn New();
            inst fn Remove(tickable: __il::Gc<crate::Zenject::ITickable>);
            inst fn RemoveFixed(tickable: __il::Gc<crate::Zenject::IFixedTickable>);
            inst fn RemoveLate(tickable: __il::Gc<crate::Zenject::ILateTickable>);
            inst fn Update();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter1(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter2(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter3(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter4(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter5(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsPaused() -> bool;
            inst fn get_Tickables() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::ITickable>>>;
            inst fn set_IsPaused(value: bool);
        }
    }
}
