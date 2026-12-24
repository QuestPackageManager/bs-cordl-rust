use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+IReferenceResolver")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "IReferenceResolver", feature = "Newtonsoft+Json+Serialization+IReferenceResolver")]
    interface IReferenceResolver, contract = IReferenceResolver_Methods {
        methods {
            virtual(3) fn AddReference(context: __il::Gc<__il::Il2CppObject>, reference: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn GetReference(context: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn IsReferenced(context: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(0) fn ResolveReference(context: __il::Gc<__il::Il2CppObject>, reference: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
