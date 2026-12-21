use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+WindowsIdentity")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "WindowsIdentity", feature = "System+Security+Principal+WindowsIdentity")]
    class WindowsIdentity: crate::System::Security::Claims::ClaimsIdentity {
        implements {
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
            crate::System::Security::Principal::IIdentity,
        }
        fields {
            pub _token: crate::System::IntPtr,
            pub _type: __il::Gc<__il::Il2CppString>,
            pub _account: crate::System::Security::Principal::WindowsAccountType,
            pub _authenticated: bool,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
        }
        methods {
            inst fn CloneAsBase() -> __il::Gc<crate::System::Security::Claims::ClaimsIdentity>;
            inst fn Dispose();
            static fn GetCurrent() -> __il::Gc<crate::System::Security::Principal::WindowsIdentity>;
            static fn GetCurrentToken() -> crate::System::IntPtr;
            inst fn GetTokenInternal() -> crate::System::IntPtr;
            static fn GetTokenName(token: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn Impersonate() -> __il::Gc<crate::System::Security::Principal::WindowsImpersonationContext>;
            ctor fn New_ClaimsIdentity_IntPtr2(claimsIdentity: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>, userToken: crate::System::IntPtr);
            ctor fn New_IntPtr_Il2CppString_WindowsAccountType__cordl_bool0(userToken: crate::System::IntPtr, _cordl_type: __il::Gc<__il::Il2CppString>, acctType: crate::System::Security::Principal::WindowsAccountType, isAuthenticated: bool);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetToken(token: crate::System::IntPtr);
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_ClaimsIdentity_IntPtr2(claimsIdentity: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>, userToken: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_IntPtr_Il2CppString_WindowsAccountType__cordl_bool0(userToken: crate::System::IntPtr, _cordl_type: __il::Gc<__il::Il2CppString>, acctType: crate::System::Security::Principal::WindowsAccountType, isAuthenticated: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_User() -> __il::Gc<crate::System::Security::Principal::SecurityIdentifier>;
        }
    }
}
