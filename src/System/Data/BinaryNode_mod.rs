#[cfg(feature = "cordl_class_System+Data+BinaryNode")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BinaryNode {
    __cordl_parent: crate::System::Data::ExpressionNode,
    pub _op: i32,
    pub _left: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
    pub _right: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Data::BinaryNode {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Data";
    const CLASS_NAME: &'static str = "BinaryNode";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Data", "BinaryNode")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "System.Data", "BinaryNode"))
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "System+Data+BinaryNode")]
impl std::ops::Deref for crate::System::Data::BinaryNode {
    type Target = crate::System::Data::ExpressionNode;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Data+BinaryNode")]
impl std::ops::DerefMut for crate::System::Data::BinaryNode {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Data+BinaryNode")]
impl crate::System::Data::BinaryNode {
    #[cfg(feature = "System+Data+BinaryNode+DataTypePrecedence")]
    pub type DataTypePrecedence = crate::System::Data::BinaryNode_DataTypePrecedence;
    pub fn BinaryCompare_CompareInfo1(
        &mut self,
        vLeft: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        vRight: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        resultType: crate::System::Data::Common::StorageType,
        op: i32,
        comparer: quest_hook::libil2cpp::Gc<crate::System::Globalization::CompareInfo>,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            crate::System::Data::Common::StorageType,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::System::Globalization::CompareInfo>,
                        ), (), i32, 5usize>("BinaryCompare")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BinaryCompare",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(self, (vLeft, vRight, resultType, op, comparer))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn BinaryCompare_Il2CppObject_Il2CppObject_StorageType_i32_0(
        &mut self,
        vLeft: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        vRight: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        resultType: crate::System::Data::Common::StorageType,
        op: i32,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            crate::System::Data::Common::StorageType,
                            i32,
                        ), (), i32, 4usize>("BinaryCompare")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BinaryCompare",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked(self, (vLeft, vRight, resultType, op))? };
        Ok(__cordl_ret.into())
    }
    pub fn Bind(
        &mut self,
        table: quest_hook::libil2cpp::Gc<crate::System::Data::DataTable>,
        list: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::System::Data::DataColumn>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Bind"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (table, list))? };
        Ok(__cordl_ret.into())
    }
    pub fn DependsOn(
        &mut self,
        column: quest_hook::libil2cpp::Gc<crate::System::Data::DataColumn>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 14u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    14u16, "DependsOn"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (column))? };
        Ok(__cordl_ret.into())
    }
    pub fn EvalBinaryOp(
        &mut self,
        op: i32,
        left: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
        right: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
        row: quest_hook::libil2cpp::Gc<crate::System::Data::DataRow>,
        version: crate::System::Data::DataRowVersion,
        recordNos: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                i32,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Data::ExpressionNode,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Data::ExpressionNode,
                                >,
                                quest_hook::libil2cpp::Gc<crate::System::Data::DataRow>,
                                crate::System::Data::DataRowVersion,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<i32>,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            6usize,
                        >("EvalBinaryOp")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "EvalBinaryOp", 6usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> = unsafe {
            cordl_method_info.invoke_unchecked(self, (op, left, right, row, version, recordNos))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Eval_0(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 6u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 6u16, "Eval"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn Eval_DataRow_DataRowVersion1(
        &mut self,
        row: quest_hook::libil2cpp::Gc<crate::System::Data::DataRow>,
        version: crate::System::Data::DataRowVersion,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 7u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 7u16, "Eval"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked(self, (row, version))? };
        Ok(__cordl_ret.into())
    }
    pub fn Eval_ExpressionNode_DataRow_DataRowVersion_Il2CppArray3(
        expr: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
        row: quest_hook::libil2cpp::Gc<crate::System::Data::DataRow>,
        version: crate::System::Data::DataRowVersion,
        recordNos: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Data::ExpressionNode,
                                >,
                                quest_hook::libil2cpp::Gc<crate::System::Data::DataRow>,
                                crate::System::Data::DataRowVersion,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<i32>,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            4usize,
                        >("Eval")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Eval",
                                4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (expr, row, version, recordNos))? };
        Ok(__cordl_ret.into())
    }
    pub fn Eval_Il2CppArray2(
        &mut self,
        recordNos: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 8u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 8u16, "Eval"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked(self, (recordNos))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetPrecedence(
        &mut self,
        storageType: crate::System::Data::Common::StorageType,
    ) -> quest_hook::libil2cpp::Result<crate::System::Data::BinaryNode_DataTypePrecedence> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::System::Data::Common::StorageType),
                            (),
                            crate::System::Data::BinaryNode_DataTypePrecedence,
                            1usize,
                        >("GetPrecedence")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetPrecedence", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::Data::BinaryNode_DataTypePrecedence =
            unsafe { cordl_method_info.invoke_unchecked(self, (storageType))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetPrecedenceType(
        code: crate::System::Data::BinaryNode_DataTypePrecedence,
    ) -> quest_hook::libil2cpp::Result<crate::System::Data::Common::StorageType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::Data::BinaryNode_DataTypePrecedence),
                            (),
                            crate::System::Data::Common::StorageType,
                            1usize,
                        >("GetPrecedenceType")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetPrecedenceType", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::Data::Common::StorageType =
            unsafe { cordl_method_info.invoke_unchecked((), (code))? };
        Ok(__cordl_ret.into())
    }
    pub fn HasLocalAggregate(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 11u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    11u16, "HasLocalAggregate"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn HasRemoteAggregate(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 12u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    12u16, "HasRemoteAggregate"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn IsConstant(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 9u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    9u16, "IsConstant"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn IsMixed(
        &mut self,
        left: crate::System::Data::Common::StorageType,
        right: crate::System::Data::Common::StorageType,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::System::Data::Common::StorageType,
                            crate::System::Data::Common::StorageType,
                        ), (), bool, 2usize>("IsMixed")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsMixed",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (left, right))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsMixedSql(
        &mut self,
        left: crate::System::Data::Common::StorageType,
        right: crate::System::Data::Common::StorageType,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::System::Data::Common::StorageType,
                            crate::System::Data::Common::StorageType,
                        ), (), bool, 2usize>("IsMixedSql")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsMixedSql",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (left, right))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsTableConstant(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 10u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    10u16, "IsTableConstant"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        table: quest_hook::libil2cpp::Gc<crate::System::Data::DataTable>,
        op: i32,
        left: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
        right: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<crate::System::Data::DataTable>,
                        i32,
                        quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
                        quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
                    ), (), (), 4usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (table, op, left, right))?
        };
        Ok(__cordl_object.into())
    }
    pub fn Optimize(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    13u16, "Optimize"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn ResultSqlType(
        &mut self,
        left: crate::System::Data::Common::StorageType,
        right: crate::System::Data::Common::StorageType,
        lc: bool,
        rc: bool,
        op: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::Data::Common::StorageType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::System::Data::Common::StorageType,
                            crate::System::Data::Common::StorageType,
                            bool,
                            bool,
                            i32,
                        ), (), crate::System::Data::Common::StorageType, 5usize>(
                            "ResultSqlType"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ResultSqlType",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::Data::Common::StorageType =
            unsafe { cordl_method_info.invoke_unchecked(self, (left, right, lc, rc, op))? };
        Ok(__cordl_ret.into())
    }
    pub fn ResultType(
        &mut self,
        left: crate::System::Data::Common::StorageType,
        right: crate::System::Data::Common::StorageType,
        lc: bool,
        rc: bool,
        op: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::Data::Common::StorageType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::System::Data::Common::StorageType,
                            crate::System::Data::Common::StorageType,
                            bool,
                            bool,
                            i32,
                        ), (), crate::System::Data::Common::StorageType, 5usize>(
                            "ResultType"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ResultType",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::Data::Common::StorageType =
            unsafe { cordl_method_info.invoke_unchecked(self, (left, right, lc, rc, op))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetTypeMismatchError(
        &mut self,
        op: i32,
        left: quest_hook::libil2cpp::Gc<crate::System::Type>,
        right: quest_hook::libil2cpp::Gc<crate::System::Type>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            i32,
                            quest_hook::libil2cpp::Gc<crate::System::Type>,
                            quest_hook::libil2cpp::Gc<crate::System::Type>,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "SetTypeMismatchError"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetTypeMismatchError",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (op, left, right))? };
        Ok(__cordl_ret.into())
    }
    pub fn SqlResultType(&mut self, typeCode: i32) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32), (), i32, 1usize>("SqlResultType")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SqlResultType",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, (typeCode))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        table: quest_hook::libil2cpp::Gc<crate::System::Data::DataTable>,
        op: i32,
        left: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
        right: quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::System::Data::DataTable>,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
                            quest_hook::libil2cpp::Gc<crate::System::Data::ExpressionNode>,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (table, op, left, right))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::System::Data::BinaryNode {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::System::Data::BinaryNode {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum BinaryNode_DataTypePrecedence {
    #[cfg_attr(feature = "derive_Default", default)]
    Boolean = -2i32,
    Byte = 3i32,
    Char = -8i32,
    DateTime = 23i32,
    DateTimeOffset = 24i32,
    Decimal = 14i32,
    Double = 18i32,
    Error = 0i32,
    Int16 = 4i32,
    Int32 = 7i32,
    Int64 = 10i32,
    SByte = 1i32,
    Single = 16i32,
    SqlBinary = -10i32,
    SqlBoolean = -1i32,
    SqlByte = 2i32,
    SqlBytes = -9i32,
    SqlChars = -7i32,
    SqlDateTime = 25i32,
    SqlDecimal = 15i32,
    SqlDouble = 19i32,
    SqlGuid = -3i32,
    SqlInt16 = 5i32,
    SqlInt32 = 8i32,
    SqlInt64 = 11i32,
    SqlMoney = 13i32,
    SqlSingle = 17i32,
    SqlString = -4i32,
    SqlXml = -6i32,
    String = -5i32,
    TimeSpan = 20i32,
    UInt16 = 6i32,
    UInt32 = 9i32,
    UInt64 = 12i32,
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Data::BinaryNode_DataTypePrecedence {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "System.Data";
    const CLASS_NAME: &'static str = "BinaryNode/DataTypePrecedence";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Data", "BinaryNode/DataTypePrecedence")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "System.Data", "BinaryNode/DataTypePrecedence"
                    )
                })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
unsafe impl quest_hook::libil2cpp::Argument for crate::System::Data::BinaryNode_DataTypePrecedence {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::System::Data::BinaryNode_DataTypePrecedence
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
unsafe impl quest_hook::libil2cpp::Returned for crate::System::Data::BinaryNode_DataTypePrecedence {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
unsafe impl quest_hook::libil2cpp::Return for crate::System::Data::BinaryNode_DataTypePrecedence {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
