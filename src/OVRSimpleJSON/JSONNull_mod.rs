use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNull")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNull", feature = "OVRSimpleJSON+JSONNull")]
    class JSONNull: crate::OVRSimpleJSON::JSONNode {
        methods {
            virtual(26) fn Clone() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            static fn CreateOrGet() -> __il::Gc<crate::OVRSimpleJSON::JSONNull>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(32) fn GetEnumerator() -> crate::OVRSimpleJSON::JSONNode_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            virtual(31) fn WriteToStringBuilder(aSB: __il::Gc<crate::System::Text::StringBuilder>, aIndent: i32, aIndentInc: i32, aMode: crate::OVRSimpleJSON::JSONTextMode);
            inst fn _ctor() = ".ctor";
            virtual(39) fn get_AsBool() -> bool;
            virtual(15) fn get_IsNull() -> bool;
            virtual(4) fn get_Tag() -> crate::OVRSimpleJSON::JSONNodeType;
            virtual(9) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(40) fn set_AsBool(value: bool);
            virtual(10) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
