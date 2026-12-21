use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Networking+PureCSharpPool_1")]
cordl_type! {
    #[il2cpp("OSCE.Networking", "PureCSharpPool`1", feature = "OSCE+Networking+PureCSharpPool_1")]
    class PureCSharpPool_1<T>: __il::Il2CppObject {
        consts {
            GROWTH_RATE: i32 = 2i32;
            INITIAL_CAPACITY: i32 = 1024i32;
        }
        types {
            #[cfg(feature = "OSCE+Networking+PureCSharpPool_1+DebugTrace")]
            pub DebugTrace = crate::OSCE::Networking::PureCSharpPool_1_DebugTrace<T>;
        }
        methods {
            static fn GetFromPool() -> T;
            static fn ResetPool();
            static fn Return(obj: T);
            static fn get_Balance() -> i32;
            static fn get_Capacity() -> i32;
            static fn get_Count() -> i32;
            static fn get_Traces() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OSCE::Networking::PureCSharpPool_1_DebugTrace<T>>>>;
        }
    }
}
#[cfg(feature = "cordl_class_OSCE+Networking+PureCSharpPool_1+DebugTrace")]
cordl_type! {
    #[il2cpp("OSCE.Networking", "PureCSharpPool`1/DebugTrace", feature = "OSCE+Networking+PureCSharpPool_1+DebugTrace")]
    class PureCSharpPool_1_DebugTrace<T>: __il::Il2CppObject {
        fields {
            pub AllocatedElement: T,
            pub Stacktrace: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
