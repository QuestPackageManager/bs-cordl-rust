use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+PermissionSet")]
cordl_type! {
    #[il2cpp("System.Security", "PermissionSet", feature = "System+Security+PermissionSet")]
    class PermissionSet: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Security::ISecurityEncodable,
        }
        fields {
            pub state: crate::System::Security::Permissions::PermissionState,
            pub list: __il::Gc<crate::System::Collections::ArrayList>,
            pub _declsec: bool,
            pub _ignored: __il::Gc<__il::Il2CppArray<bool>>,
        }
        methods {
            inst fn CasOnlyDemand(skip: i32);
            virtual(11) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn Demand();
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsEmpty() -> bool;
            inst fn IsUnrestricted() -> bool;
            ctor fn New_0();
            ctor fn New_IPermission2(perm: __il::Gc<crate::System::Security::IPermission>);
            ctor fn New_PermissionState1(state: crate::System::Security::Permissions::PermissionState);
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ToXml() -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IPermission2(perm: __il::Gc<crate::System::Security::IPermission>) = ".ctor";
            inst fn _ctor_PermissionState1(state: crate::System::Security::Permissions::PermissionState) = ".ctor";
            virtual(14) fn get_Count() -> i32;
            virtual(15) fn get_IsSynchronized() -> bool;
            virtual(16) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
