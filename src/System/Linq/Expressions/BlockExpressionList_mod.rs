use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+BlockExpressionList")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "BlockExpressionList", feature = "System+Linq+Expressions+BlockExpressionList")]
    class BlockExpressionList: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _block: __il::Gc<crate::System::Linq::Expressions::BlockExpression>,
            pub _arg0: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            inst fn Add(item: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn Clear();
            inst fn Contains(item: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            inst fn IndexOf(item: __il::Gc<crate::System::Linq::Expressions::Expression>) -> i32;
            inst fn Insert(index: i32, item: __il::Gc<crate::System::Linq::Expressions::Expression>);
            ctor fn New(provider: __il::Gc<crate::System::Linq::Expressions::BlockExpression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn Remove(item: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(provider: __il::Gc<crate::System::Linq::Expressions::BlockExpression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn set_Item(index: i32, value: __il::Gc<crate::System::Linq::Expressions::Expression>);
        }
    }
}
