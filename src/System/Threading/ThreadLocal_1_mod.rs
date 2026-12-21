use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadLocal_1")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadLocal`1", feature = "System+Threading+ThreadLocal_1")]
    class ThreadLocal_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_valueFactory: __il::Gc<crate::System::Func_1<T>>,
            pub m_idComplement: i32,
            pub m_initialized: bool,
            pub m_linkedSlot: __il::Gc<crate::System::Threading::ThreadLocal_1_LinkedSlot<T>>,
            pub m_trackAllValues: bool,
        }
        types {
            #[cfg(feature = "System+Threading+ThreadLocal_1+FinalizationHelper")]
            pub FinalizationHelper = crate::System::Threading::ThreadLocal_1_FinalizationHelper<T>;
            #[cfg(feature = "System+Threading+ThreadLocal_1+IdManager")]
            pub IdManager = crate::System::Threading::ThreadLocal_1_IdManager<T>;
            #[cfg(feature = "System+Threading+ThreadLocal_1+LinkedSlot")]
            pub LinkedSlot = crate::System::Threading::ThreadLocal_1_LinkedSlot<T>;
            #[cfg(feature = "System+Threading+ThreadLocal_1+LinkedSlotVolatile")]
            pub LinkedSlotVolatile = crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>;
        }
        methods {
            inst fn CreateLinkedSlot(slotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>, id: i32, value: T);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            static fn GetNewTableSize(minSize: i32) -> i32;
            inst fn GetValueSlow() -> T;
            inst fn GrowTable(table: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>>, minLength: i32);
            inst fn Initialize(valueFactory: __il::Gc<crate::System::Func_1<T>>, trackAllValues: bool);
            ctor fn New_0();
            ctor fn New_Func_1_1(valueFactory: __il::Gc<crate::System::Func_1<T>>);
            inst fn SetValueSlow(value: T, slotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Func_1_1(valueFactory: __il::Gc<crate::System::Func_1<T>>) = ".ctor";
            inst fn get_IsValueCreated() -> bool;
            inst fn get_Value() -> T;
            inst fn set_Value(value: T);
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadLocal_1+FinalizationHelper")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadLocal`1/FinalizationHelper", feature = "System+Threading+ThreadLocal_1+FinalizationHelper")]
    class ThreadLocal_1_FinalizationHelper<T>: __il::Il2CppObject {
        fields {
            pub SlotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>,
            pub m_trackAllValues: bool,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New(slotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>, trackAllValues: bool);
            inst fn _ctor(slotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>, trackAllValues: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadLocal_1+IdManager")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadLocal`1/IdManager", feature = "System+Threading+ThreadLocal_1+IdManager")]
    class ThreadLocal_1_IdManager<T>: __il::Il2CppObject {
        fields {
            pub m_nextIdToTry: i32,
            pub m_freeIds: __il::Gc<crate::System::Collections::Generic::List_1<bool>>,
        }
        methods {
            inst fn GetId() -> i32;
            ctor fn New();
            inst fn ReturnId(id: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadLocal_1+LinkedSlot")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadLocal`1/LinkedSlot", feature = "System+Threading+ThreadLocal_1+LinkedSlot")]
    class ThreadLocal_1_LinkedSlot<T>: __il::Il2CppObject {
        fields {
            pub Next: __il::Gc<crate::System::Threading::ThreadLocal_1_LinkedSlot<T>>,
            pub Previous: __il::Gc<crate::System::Threading::ThreadLocal_1_LinkedSlot<T>>,
            pub SlotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>,
            pub Value: T,
        }
        methods {
            ctor fn New(slotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>);
            inst fn _ctor(slotArray: __il::Gc<__il::Il2CppArray<crate::System::Threading::ThreadLocal_1_LinkedSlotVolatile<T>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ThreadLocal_1+LinkedSlotVolatile")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadLocal`1/LinkedSlotVolatile", feature = "System+Threading+ThreadLocal_1+LinkedSlotVolatile")]
    struct ThreadLocal_1_LinkedSlotVolatile<T> {
        fields {
            pub Value: __il::Gc<crate::System::Threading::ThreadLocal_1_LinkedSlot<T>>,
        }
    }
}
