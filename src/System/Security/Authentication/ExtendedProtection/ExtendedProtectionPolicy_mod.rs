use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Authentication+ExtendedProtection+ExtendedProtectionPolicy"
)]
cordl_type! {
    #[il2cpp("System.Security.Authentication.ExtendedProtection", "ExtendedProtectionPolicy", feature = "System+Security+Authentication+ExtendedProtection+ExtendedProtectionPolicy")]
    class ExtendedProtectionPolicy: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            ctor fn New_PolicyEnforcement0(policyEnforcement: crate::System::Security::Authentication::ExtendedProtection::PolicyEnforcement);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_PolicyEnforcement0(policyEnforcement: crate::System::Security::Authentication::ExtendedProtection::PolicyEnforcement) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
