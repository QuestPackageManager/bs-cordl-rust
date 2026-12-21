use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+StreamingContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "StreamingContext", feature = "System+Runtime+Serialization+StreamingContext")]
    struct StreamingContext {
        fields {
            pub m_additionalContext: __il::Gc<__il::Il2CppObject>,
            pub m_state: crate::System::Runtime::Serialization::StreamingContextStates,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_Il2CppObject1(state: crate::System::Runtime::Serialization::StreamingContextStates, additional: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_StreamingContextStates0(state: crate::System::Runtime::Serialization::StreamingContextStates) = ".ctor";
            inst fn get_Context() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_State() -> crate::System::Runtime::Serialization::StreamingContextStates;
        }
    }
}
