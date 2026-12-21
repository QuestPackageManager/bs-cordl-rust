use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+PredictiveParser")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "PredictiveParser", feature = "UnityEngine+InputSystem+Utilities+PredictiveParser")]
    struct PredictiveParser {
        fields {
            pub m_Position: i32,
        }
        methods {
            inst fn AcceptInt(str: crate::System::ReadOnlySpan_1<char>);
            inst fn AcceptSingleChar(str: crate::System::ReadOnlySpan_1<char>, c: char) -> bool;
            inst fn AcceptString(input: crate::System::ReadOnlySpan_1<char>, output: __il::ByRefMut<crate::System::ReadOnlySpan_1<char>>) -> bool;
            inst fn ExpectInt(str: crate::System::ReadOnlySpan_1<char>) -> i32;
            inst fn ExpectSingleChar(str: crate::System::ReadOnlySpan_1<char>, c: char);
            inst fn ExpectString(str: crate::System::ReadOnlySpan_1<char>) -> crate::System::ReadOnlySpan_1<char>;
        }
    }
}
