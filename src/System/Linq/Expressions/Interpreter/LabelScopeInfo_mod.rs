use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LabelScopeInfo")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LabelScopeInfo", feature = "System+Linq+Expressions+Interpreter+LabelScopeInfo")]
    class LabelScopeInfo: __il::Il2CppObject {
        fields {
            pub _labels: __il::Gc<crate::System::Linq::Expressions::Interpreter::HybridReferenceDictionary_2<__il::Gc<crate::System::Linq::Expressions::LabelTarget>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>>>,
            pub Kind: crate::System::Linq::Expressions::Interpreter::LabelScopeKind,
            pub Parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>,
        }
        methods {
            inst fn AddLabelInfo(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, info: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>);
            inst fn ContainsTarget(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> bool;
            ctor fn New(parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>, kind: crate::System::Linq::Expressions::Interpreter::LabelScopeKind);
            inst fn TryGetLabelInfo(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, info: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>>) -> bool;
            inst fn _ctor(parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>, kind: crate::System::Linq::Expressions::Interpreter::LabelScopeKind) = ".ctor";
            inst fn get_CanJumpInto() -> bool;
        }
    }
}
