use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Volatile")]
cordl_type! {
    #[il2cpp("System.Threading", "Volatile", feature = "System+Threading+Volatile")]
    class Volatile: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Threading+Volatile+VolatileBoolean")]
            pub VolatileBoolean = crate::System::Threading::Volatile_VolatileBoolean;
            #[cfg(feature = "System+Threading+Volatile+VolatileInt32")]
            pub VolatileInt32 = crate::System::Threading::Volatile_VolatileInt32;
            #[cfg(feature = "System+Threading+Volatile+VolatileObject")]
            pub VolatileObject = crate::System::Threading::Volatile_VolatileObject;
        }
        methods {
            static fn Read_ByRefMut0(location: __il::ByRefMut<bool>) -> bool = "Read";
            static fn Read_ByRefMut1(location: __il::ByRefMut<i32>) -> i32 = "Read";
            static fn Read_ByRefMut2<T>(location: __il::ByRefMut<T>) -> T = "Read";
            static fn Read_ByRefMut3(location: __il::ByRefMut<i64>) -> i64 = "Read";
            static fn Write_T2<T>(location: __il::ByRefMut<T>, value: T) = "Write";
            static fn Write__cordl_bool0(location: __il::ByRefMut<bool>, value: bool) = "Write";
            static fn Write_i32_1(location: __il::ByRefMut<i32>, value: i32) = "Write";
            static fn Write_i64_3(location: __il::ByRefMut<i64>, value: i64) = "Write";
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Volatile+VolatileBoolean")]
cordl_type! {
    #[il2cpp("System.Threading", "Volatile/VolatileBoolean", feature = "System+Threading+Volatile+VolatileBoolean")]
    struct Volatile_VolatileBoolean {
        fields {
            pub Value: bool,
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Volatile+VolatileInt32")]
cordl_type! {
    #[il2cpp("System.Threading", "Volatile/VolatileInt32", feature = "System+Threading+Volatile+VolatileInt32")]
    struct Volatile_VolatileInt32 {
        fields {
            pub Value: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Volatile+VolatileObject")]
cordl_type! {
    #[il2cpp("System.Threading", "Volatile/VolatileObject", feature = "System+Threading+Volatile+VolatileObject")]
    struct Volatile_VolatileObject {
        fields {
            pub Value: __il::Gc<__il::Il2CppObject>,
        }
    }
}
