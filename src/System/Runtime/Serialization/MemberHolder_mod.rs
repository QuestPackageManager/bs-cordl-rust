use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+MemberHolder")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "MemberHolder", feature = "System+Runtime+Serialization+MemberHolder")]
    class MemberHolder: __il::Il2CppObject {
        fields {
            pub _memberType: __il::Gc<crate::System::Type>,
            pub _context: crate::System::Runtime::Serialization::StreamingContext,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, ctx: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
