use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+IReferenceService")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "IReferenceService", feature = "System+ComponentModel+Design+IReferenceService")]
    interface IReferenceService, contract = IReferenceService_Methods {
        methods {
            virtual(1) fn GetName(reference: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn GetReference(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn GetReferences(baseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}
