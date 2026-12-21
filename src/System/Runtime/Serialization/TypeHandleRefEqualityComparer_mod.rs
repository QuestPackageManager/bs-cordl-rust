use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TypeHandleRefEqualityComparer")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TypeHandleRefEqualityComparer", feature = "System+Runtime+Serialization+TypeHandleRefEqualityComparer")]
    class TypeHandleRefEqualityComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::System::Runtime::Serialization::TypeHandleRef>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::System::Runtime::Serialization::TypeHandleRef>, y: __il::Gc<crate::System::Runtime::Serialization::TypeHandleRef>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::System::Runtime::Serialization::TypeHandleRef>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
