use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNumber")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNumber", feature = "OVRSimpleJSON+JSONNumber")]
    class JSONNumber: crate::OVRSimpleJSON::JSONNode {
        fields {
            pub m_Data: f64,
        }
        methods {
            virtual(25) fn Clear();
            virtual(26) fn Clone() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            static fn IsNumeric(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_Il2CppString1(aData: __il::Gc<__il::Il2CppString>);
            ctor fn New_f64_0(aData: f64);
            virtual(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn _ctor_Il2CppString1(aData: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_f64_0(aData: f64) = ".ctor";
            virtual(33) fn get_AsDouble() -> f64;
            virtual(41) fn get_AsLong() -> i64;
            virtual(43) fn get_AsULong() -> u64;
            virtual(12) fn get_IsNumber() -> bool;
            virtual(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            virtual(9) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(34) fn set_AsDouble(value: f64);
            virtual(42) fn set_AsLong(value: i64);
            virtual(44) fn set_AsULong(value: u64);
            virtual(10) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
