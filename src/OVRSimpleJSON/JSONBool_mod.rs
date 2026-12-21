use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONBool")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONBool", feature = "OVRSimpleJSON+JSONBool")]
    class JSONBool: crate::OVRSimpleJSON::JSONNode {
        fields {
            pub m_Data: bool,
        }
        methods {
            virtual(25) fn Clear();
            virtual(26) fn Clone() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppString1(aData: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool0(aData: bool);
            virtual(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn _ctor_Il2CppString1(aData: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool0(aData: bool) = ".ctor";
            virtual(39) fn get_AsBool() -> bool;
            virtual(14) fn get_IsBoolean() -> bool;
            virtual(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            virtual(9) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(40) fn set_AsBool(value: bool);
            virtual(10) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
