use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Module")]
cordl_type! {
    #[il2cpp("System.Reflection", "Module", feature = "System+Reflection+Module")]
    class Module: __il::Il2CppObject, contract = Module_Methods {
        implements {
            crate::System::Reflection::ICustomAttributeProvider,
            crate::System::Runtime::InteropServices::_Module,
            crate::System::Runtime::Serialization::ISerializable,
        }
        consts {
            DefaultLookup: i32 = 28i32;
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn FilterTypeNameIgnoreCaseImpl(cls: __il::Gc<crate::System::Type>, filterCriteria: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn FilterTypeNameImpl(cls: __il::Gc<crate::System::Type>, filterCriteria: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(2) fn GetHashCode() -> i32;
            virtual(16) fn GetModuleVersionId() -> crate::System::Guid;
            virtual(15) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(11) fn IsResource() -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Assembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(9) fn get_ModuleVersionId() -> crate::System::Guid;
            virtual(10) fn get_ScopeName() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::Module>, right: __il::Gc<crate::System::Reflection::Module>) -> bool;
        }
    }
}
