use ks_core::compiler::serializer::Serializer;
use ks_vm::runner::ir::instructions::{
    ADD, AND, ASC, ASN, ASV, ASV8, ASV16, BWAND, BWOR, CALL, CLR, CPY, DEC, DIV, EQ, FREE, FREE8,
    FREE16, GE, GT, INC, JMP, JNZ, JZ, LBF, LBT, LDC, LDC8, LDC16, LDCP, LDCP8, LDCP16, LDF, LDFC,
    LDFN, LDI, LDI8, LDI16, LDI32, LDN, LDS, LDV, LDV8, LDV16, LE, LEN, LT, MUL, NE, NOT, OR, RET,
    SHL, SHR, STR, SUB, XOR,
};
use ks_vm::types::Pointer;
use ks_vm::{Assign, VMHelper};
use ks_vm::{CallStack, Collection, Function, GVS, NativeCall, Runner, Stack, VMError, VMResult};

use ks_vm::gcs::{GCS, Variable};

use ks_core::compiler::instructions::Instruction;

use crate::drivers::KsDriver;
use crate::drivers::utils::operation;
use paste::paste;

#[test]
fn load_const_null() -> VMResult<()> {
    let driver = KsDriver::runner_new(vec![LDN])?;

    assert_eq!(driver.runner.pc, 1);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), Variable::null());

    Ok(())
}

#[test]
fn load_const_int_8() -> VMResult<()> {
    let int = 10i64;
    let variable = Variable::from(int);

    let driver = KsDriver::runner_new(vec![LDI8, int as u8])?;

    assert_eq!(driver.runner.pc, 2);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

#[test]
fn load_const_int_16() -> VMResult<()> {
    let int = 10i64;
    let le_int = int.to_le_bytes();
    let variable = Variable::from(int);

    let driver = KsDriver::runner_new(vec![LDI16, le_int[0], le_int[1]])?;

    assert_eq!(driver.runner.pc, 3);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

#[test]
fn load_const_int_32() -> VMResult<()> {
    let int = 10i64;
    let le_int = int.to_le_bytes();
    let variable = Variable::from(int);

    let driver = KsDriver::runner_new(vec![LDI32, le_int[0], le_int[1], le_int[2], le_int[3]])?;

    assert_eq!(driver.runner.pc, 5);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

#[test]
fn load_const_int() -> VMResult<()> {
    let int = 10i64;
    let le_int = int.to_le_bytes();
    let variable = Variable::from(int);

    let driver = KsDriver::runner_new(vec![
        LDI, le_int[0], le_int[1], le_int[2], le_int[3], le_int[4], le_int[5], le_int[6], le_int[7],
    ])?;

    assert_eq!(driver.runner.pc, 9);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

#[test]
fn load_const_float() -> VMResult<()> {
    let float = 3.14f64;
    let le_float = float.to_bits().to_le_bytes();
    let variable = Variable::from(float);

    let driver = KsDriver::runner_new(vec![
        LDF,
        le_float[0],
        le_float[1],
        le_float[2],
        le_float[3],
        le_float[4],
        le_float[5],
        le_float[6],
        le_float[7],
    ])?;

    assert_eq!(driver.runner.pc, 9);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

// #[test]
// fn load_const_string() -> VMResult<()> {
//     let string = String::from("Hello World");
//     let mut bytes = string.as_bytes().to_vec();
//     let variable = Variable::string(0);
//
//     let mut instruction = vec![LDS, string.len() as u8, 0, 0, 0];
//     instruction.append(&mut bytes);
//
//     let driver = KsDriver::runner_new(instruction)?;
//
//     assert_eq!(driver.runner.pc, 16);
//     assert_eq!(driver.runner.acc.get(0), Some(&0));
//     assert_eq!(driver.gvs.storage[0], Some(variable));
//     assert_eq!(driver.gvs.collections[0], Collection::String(string));
//
//     Ok(())
// }

#[test]
fn load_const_boolean_false() -> VMResult<()> {
    let variable = Variable::from(false);

    let driver = KsDriver::runner_new(vec![LBF])?;

    assert_eq!(driver.runner.pc, 1);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

#[test]
fn load_const_boolean_true() -> VMResult<()> {
    let variable = Variable::from(true);

    let driver = KsDriver::runner_new(vec![LBT])?;

    assert_eq!(driver.runner.pc, 1);
    assert_eq!(driver.runner.acc.variable(0)?.clone(), variable);

    Ok(())
}

// #[test]
// fn load_const_with_free_storage() -> VMResult<()> {
//     let integer = 100i64;
//     let le_integer = integer.to_le_bytes();
//     let variable = Variable::from(integer).with_owners(1);
//
//     let storage = vec![None, Some(Variable::from(250).with_owners(1))];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, Some(vec![0]), None);
//
//     let driver = KsDriver::runner_configured(None, gvs, vec![LDI8, le_integer[0]])?;
//
//     assert_eq!(driver.runner.pc, 2);
//     assert_eq!(driver.runner.acc.get(0), Some(&0));
//     assert_eq!(driver.gvs.storage[0], Some(variable));
//
//     assert_eq!(
//         driver.gvs.storage[0],
//         Some(Variable::from(integer).with_owners(1)),
//     );
//
//     Ok(())
// }
//
// #[test]
// fn load_var_8() -> VMResult<()> {
//     let mut int = Variable::from(67);
//     int.owners += 1;
//     let storage_id = 0;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(int)]), None, None, None);
//     let runner =
//         KsDriver::runner_default(None, Some(Stack::from(vec![storage_id])), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDV8, 0])?;
//
//     let variable = driver.gvs.storage[0].clone().unwrap();
//
//     assert_eq!(variable.owners, 2);
//     assert_eq!(driver.runner.pc, 2);
//     assert_eq!(driver.runner.acc.get(0), Some(&0));
//
//     Ok(())
// }
//
// #[test]
// fn load_var_16() -> VMResult<()> {
//     let mut int = Variable::from(67);
//     int.owners += 1;
//     let storage_id = 0;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(int)]), None, None, None);
//     let runner =
//         KsDriver::runner_default(None, Some(Stack::from(vec![storage_id])), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDV16, 0, 0])?;
//
//     let variable = driver.gvs.storage[0].clone().unwrap();
//
//     assert_eq!(variable.owners, 2);
//     assert_eq!(driver.runner.pc, 3);
//     assert_eq!(driver.runner.acc.get(0), Some(&0));
//
//     Ok(())
// }
//
// #[test]
// fn load_var() -> VMResult<()> {
//     let mut int = Variable::from(67);
//     int.owners += 1;
//     let storage_id = 0;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(int)]), None, None, None);
//     let runner =
//         KsDriver::runner_default(None, Some(Stack::from(vec![storage_id])), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDV, 0, 0, 0, 0])?;
//
//     let variable = driver.gvs.storage[0].clone().unwrap();
//
//     assert_eq!(variable.owners, 2);
//     assert_eq!(driver.runner.pc, 5);
//     assert_eq!(driver.runner.acc.get(0), Some(&0));
//
//     Ok(())
// }
//
// #[test]
// fn load_var_invalid_storage_id() -> VMResult<()> {
//     let storage_id = 5;
//     let runner =
//         KsDriver::runner_default(None, Some(Stack::from(vec![storage_id])), None, None, None);
//
//     let err = KsDriver::runner_configured(runner, None, vec![LDV8, 0]).unwrap_err();
//     assert_eq!(
//         err,
//         VMError::from(format!("Cannot access variable {}", storage_id))
//     );
//
//     Ok(())
// }
//
// #[test]
// fn load_var_invalid_slot() -> VMResult<()> {
//     let slot = 10;
//
//     let err = KsDriver::runner(vec![LDV8, slot as u8]).unwrap_err();
//     assert_eq!(
//         err,
//         VMError::from(format!("Cannot get storage_id by slot {}", slot))
//     );
//
//     Ok(())
// }
//
// #[test]
// fn jump_positive() -> VMResult<()> {
//     let runner = KsDriver::runner_default(None, None, None, None, None);
//     let jump_offset = 32;
//
//     let driver = KsDriver::runner_configured(runner, None, vec![JMP, jump_offset as u8, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, jump_offset as Pointer);
//
//     Ok(())
// }
//
// #[test]
// fn jump_negative() -> VMResult<()> {
//     let initial_pc = 6;
//     let jump_offset = -5;
//     let le_jump_offset = (-5i32).to_le_bytes();
//
//     let runner = KsDriver::runner_default(None, None, Some(initial_pc), None, None);
//     let driver = KsDriver::runner_configured(
//         runner,
//         None,
//         vec![
//             0x0,
//             0x0,
//             0x0,
//             0x0,
//             0x0,
//             0x0,
//             JMP,
//             le_jump_offset[0],
//             le_jump_offset[1],
//             le_jump_offset[2],
//             le_jump_offset[3],
//         ],
//     )?;
//
//     assert_eq!(
//         driver.runner.pc,
//         initial_pc.saturating_add_signed(jump_offset as isize) as Pointer
//     );
//
//     Ok(())
// }
//
// operation!(add, vec![ADD], +);
//
// #[test]
// fn add_string_string() -> VMResult<()> {
//     let string_left = String::from("Hello,");
//     let string_right = String::from(" world!");
//     let string_result = format!("{}{}", string_left, string_right);
//
//     let mut variable_left = Variable::string(0);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::string(1);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::string(2);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         Some(vec![
//             Collection::String(string_left),
//             Collection::String(string_right),
//         ]),
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ADD])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//
//     assert_eq!(driver.gvs.collections[2], Collection::String(string_result));
//     assert_eq!(gvs_variable1_result, variable_result);
//     Ok(())
// }
//
// operation!(minus, vec![SUB], -);
// operation!(mul, vec![MUL], *);
//
// #[test]
// fn div_int_int() -> VMResult<()> {
//     let int_left = 10;
//     let int_right = 20;
//
//     let mut variable_left = Variable::from(int_left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(int_right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(int_left as f64 / int_right as f64);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![DIV])?;
//
//     Ok(())
// }
//
// #[test]
// fn div_int_float() -> VMResult<()> {
//     let int_left = 10;
//     let float_right = 3.14;
//
//     let mut variable_left = Variable::from(int_left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(float_right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from((int_left as f64) / float_right);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![DIV])?;
//
//     Ok(())
// }
//
// #[test]
// fn div_float_int() -> VMResult<()> {
//     let float_left = 3.14;
//     let int_right = 10;
//
//     let mut variable_left = Variable::from(float_left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(int_right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(float_left / (int_right as f64));
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![DIV])?;
//
//     Ok(())
// }
//
// #[test]
// fn div_float_float() -> VMResult<()> {
//     let float_left = 3.14;
//     let float_right = 1.23;
//
//     let mut variable_left = Variable::from(float_left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(float_right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(float_left / float_right);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![DIV])?;
//
//     Ok(())
// }
//
// #[test]
// fn div_zero_division_error() -> VMResult<()> {
//     let float_left = 3.14;
//     let float_right = 0.0;
//
//     let mut variable_left = Variable::from(float_left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(float_right);
//     variable_right.owners = 2;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         None,
//         None,
//         None,
//     );
//
//     let err = KsDriver::runner_configured(runner, gvs, vec![DIV]).unwrap_err();
//
//     assert_eq!(err, VMError::from("Zero division error"));
//
//     Ok(())
// }
//
// operation!(eq, vec![EQ], ==);
//
// #[test]
// fn eq_string_string() -> VMResult<()> {
//     let string_left = String::from("Hello,");
//     let string_right = String::from(" world!");
//
//     let mut variable_left = Variable::string(0);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::string(1);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(string_left == string_right);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         Some(vec![
//             Collection::String(string_left),
//             Collection::String(string_right),
//         ]),
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![EQ])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//     assert_eq!(gvs_variable1_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn eq_boolean_boolean_true() -> VMResult<()> {
//     let left = true;
//     let right = true;
//
//     let mut variable_left = Variable::from(left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(left == right);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![EQ])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//     assert_eq!(gvs_variable1_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn eq_boolean_boolean_false() -> VMResult<()> {
//     let left = false;
//     let right = true;
//
//     let mut variable_left = Variable::from(left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(left == right);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![EQ])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//     assert_eq!(gvs_variable1_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn eq_null_null_true() -> VMResult<()> {
//     let mut variable_left = Variable::null();
//     variable_left.owners = 2;
//     let mut variable_right = Variable::null();
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(true);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![EQ])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//     assert_eq!(gvs_variable1_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn eq_null_null_false() -> VMResult<()> {
//     let mut variable_left = Variable::from(100);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::null();
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(false);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![EQ])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//     assert_eq!(gvs_variable1_result, variable_result);
//
//     Ok(())
// }
//
// operation!(greater_eq, vec![GE], >=);
// operation!(greater, vec![GT], >);
// operation!(less_eq, vec![LE], <=);
// operation!(less, vec![LT], <);
//
// operation!(not_eq, vec![NE], !=);
//
// #[test]
// fn not_eq_string_string() -> VMResult<()> {
//     let string_left = String::from("Hello,");
//     let string_right = String::from(" world!");
//
//     let mut variable_left = Variable::string(0);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::string(1);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(string_left != string_right);
//     variable_result.owners = 1;
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0, 1])),
//         Some(Stack::from(vec![0, 1])),
//         None,
//         None,
//         None,
//     );
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable_left), Some(variable_right)]),
//         Some(vec![
//             Collection::String(string_left),
//             Collection::String(string_right),
//         ]),
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![NE])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     let gvs_variable1_left = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable1_right = driver.gvs.storage[1].clone().unwrap();
//     let gvs_variable1_result = driver.gvs.storage[2].clone().unwrap();
//
//     assert_eq!(gvs_variable1_left.owners, 1);
//     assert_eq!(gvs_variable1_right.owners, 1);
//     assert_eq!(gvs_variable1_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn and_true() -> VMResult<()> {
//     let left = true;
//     let right = true;
//
//     let mut variable_left = Variable::from(left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(left && right);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![AND])?;
//
//     Ok(())
// }
//
// #[test]
// fn and_false() -> VMResult<()> {
//     let left = true;
//     let right = false;
//
//     let mut variable_left = Variable::from(left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(left && right);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![AND])?;
//
//     Ok(())
// }
//
// #[test]
// fn or_true() -> VMResult<()> {
//     let left = false;
//     let right = true;
//
//     let mut variable_left = Variable::from(left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(left || right);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![OR])?;
//
//     Ok(())
// }
//
// #[test]
// fn or_false() -> VMResult<()> {
//     let left = false;
//     let right = false;
//
//     let mut variable_left = Variable::from(left);
//     variable_left.owners = 2;
//     let mut variable_right = Variable::from(right);
//     variable_right.owners = 2;
//     let mut variable_result = Variable::from(left || right);
//     variable_result.owners = 1;
//
//     KsDriver::operation_test(variable_left, variable_right, variable_result, vec![OR])?;
//
//     Ok(())
// }
//
// #[test]
// fn not_true() -> VMResult<()> {
//     let value = true;
//
//     let mut variable_left = Variable::from(value);
//     variable_left.owners = 2;
//     let mut variable_result = Variable::from(!value);
//     variable_result.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(variable_left)]), None, None, None);
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0])),
//         Some(Stack::from(vec![0])),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![NOT])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &1);
//
//     let gvs_variable_value = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable_result = driver.gvs.storage[1].clone().unwrap();
//
//     assert_eq!(gvs_variable_value.owners, 1);
//     assert_eq!(gvs_variable_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn not_false() -> VMResult<()> {
//     let value = false;
//
//     let mut variable_left = Variable::from(value);
//     variable_left.owners = 2;
//     let mut variable_result = Variable::from(!value);
//     variable_result.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(variable_left)]), None, None, None);
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0])),
//         Some(Stack::from(vec![0])),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![NOT])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &1);
//
//     let gvs_variable_value = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable_result = driver.gvs.storage[1].clone().unwrap();
//
//     assert_eq!(gvs_variable_value.owners, 1);
//     assert_eq!(gvs_variable_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn increment() -> VMResult<()> {
//     let value = 10;
//
//     let mut variable_left = Variable::from(value);
//     variable_left.owners = 2;
//     let mut variable_result = Variable::from(value + 1);
//     variable_result.owners = 2;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(variable_left)]), None, None, None);
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0])),
//         Some(Stack::from(vec![0])),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![INC])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &0);
//
//     let gvs_variable_result = driver.gvs.storage[0].clone().unwrap();
//
//     assert_eq!(gvs_variable_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn decrement() -> VMResult<()> {
//     let value = 10;
//
//     let mut variable_left = Variable::from(value);
//     variable_left.owners = 2;
//     let mut variable_result = Variable::from(value - 1);
//     variable_result.owners = 2;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(variable_left)]), None, None, None);
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0])),
//         Some(Stack::from(vec![0])),
//         None,
//         None,
//         None,
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![DEC])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &0);
//
//     let gvs_variable_result = driver.gvs.storage[0].clone().unwrap();
//
//     assert_eq!(gvs_variable_result, variable_result);
//
//     Ok(())
// }
//
// #[test]
// fn clone_primitive() -> VMResult<()> {
//     let value = 10;
//
//     let mut variable = Variable::from(value);
//     variable.owners = 2;
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(variable.clone())]), None, None, None);
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0])),
//         Some(Stack::from(vec![0])),
//         None,
//         None,
//         None,
//     );
//
//     variable.owners = 1;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CPY])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &1);
//
//     let gvs_variable_original = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable_result = driver.gvs.storage[1].clone().unwrap();
//
//     assert_eq!(gvs_variable_original, variable);
//     assert_eq!(gvs_variable_result, variable);
//
//     Ok(())
// }
//
// #[test]
// fn clone_collection_string() -> VMResult<()> {
//     let value = String::from("Hello World");
//
//     let mut variable = Variable::string(0);
//     variable.owners = 2;
//
//     let mut variable_new = Variable::string(1);
//     variable_new.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(
//         Some(vec![Some(variable.clone())]),
//         Some(vec![Collection::String(value.clone())]),
//         None,
//         None,
//     );
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![0])),
//         Some(Stack::from(vec![0])),
//         None,
//         None,
//         None,
//     );
//
//     variable.owners = 1;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CPY])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &1);
//
//     let gvs_variable_original = driver.gvs.storage[0].clone().unwrap();
//     let gvs_variable_result = driver.gvs.storage[1].clone().unwrap();
//
//     let string_original = driver.gvs.collections.get(0).unwrap();
//     let string_new = driver.gvs.collections.get(1).unwrap();
//
//     assert_eq!(string_original, &Collection::String(value.clone()));
//     assert_eq!(string_new, &Collection::String(value));
//
//     assert_eq!(gvs_variable_original.owners, 1);
//
//     assert_eq!(gvs_variable_original, variable);
//     assert_eq!(gvs_variable_result, variable_new);
//
//     Ok(())
// }
//
// #[test]
// fn clone_collection() -> VMResult<()> {
//     let value = vec![0, 1, 2, 3];
//     let mut variable = Variable::collection(0).with_owners(2);
//     let storage = vec![
//         Some(Variable::from(123).with_owners(1)),
//         Some(Variable::from(67).with_owners(1)),
//         Some(Variable::from(32).with_owners(1)),
//         Some(Variable::from(94).with_owners(1)),
//         Some(variable.clone()),
//     ];
//
//     let new_value = vec![5, 6, 7, 8];
//     let new_variable = Variable::collection(1).with_owners(1);
//     let new_storage = vec![
//         Some(Variable::from(123).with_owners(1)),
//         Some(Variable::from(67).with_owners(1)),
//         Some(Variable::from(32).with_owners(1)),
//         Some(Variable::from(94).with_owners(1)),
//         Some(variable.clone().with_owners(1)),
//         Some(Variable::from(123).with_owners(1)),
//         Some(Variable::from(67).with_owners(1)),
//         Some(Variable::from(32).with_owners(1)),
//         Some(Variable::from(94).with_owners(1)),
//         Some(new_variable.clone()),
//     ];
//
//     let mut variable_new = Variable::collection(1);
//     variable_new.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(
//         Some(storage),
//         Some(vec![Collection::Stack(value.clone())]),
//         None,
//         None,
//     );
//
//     let runner = KsDriver::runner_default(
//         Some(Stack::from(vec![4])),
//         Some(Stack::from(vec![4])),
//         None,
//         None,
//         None,
//     );
//
//     variable.owners = 1;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CPY])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0).unwrap(), &9);
//
//     let gvs_variable_original = driver.gvs.storage[4].clone().unwrap();
//     let gvs_variable_result = driver.gvs.storage[9].clone().unwrap();
//
//     assert_eq!(driver.gvs.storage, new_storage);
//
//     let stack_original = driver.gvs.collections.get(0).unwrap();
//     let stack_new = driver.gvs.collections.get(1).unwrap();
//
//     assert_eq!(stack_original, &Collection::Stack(value.clone()));
//     assert_eq!(stack_new, &Collection::Stack(new_value));
//
//     assert_eq!(gvs_variable_original.owners, 1);
//
//     assert_eq!(gvs_variable_original, variable);
//     assert_eq!(gvs_variable_result, variable_new);
//
//     Ok(())
// }
//
// #[test]
// fn load_collection() -> VMResult<()> {
//     let collection = Collection::Stack(vec![0, 1, 2, 3]);
//     let storage = vec![
//         Some(Variable::from(1).with_owners(1)),
//         Some(Variable::from(2).with_owners(1)),
//         Some(Variable::from(3).with_owners(1)),
//         Some(Variable::from(4).with_owners(1)),
//     ];
//
//     let storage_len = storage.len();
//
//     let mut variable_collection = Variable::collection(0);
//     variable_collection.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = Stack::from(vec![0, 1, 2, 3]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDC, storage_len as u8, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.gvs.storage.len(), 5);
//
//     let gvs_variable_collection = driver.gvs.storage[4].clone().unwrap();
//
//     assert_eq!(gvs_variable_collection, variable_collection);
//
//     let gvs_collection = &driver.gvs.collections[0];
//     assert_eq!(gvs_collection, &collection);
//
//     Ok(())
// }
//
// #[test]
// fn load_collection_8() -> VMResult<()> {
//     let collection = Collection::Stack(vec![0, 1, 2, 3]);
//     let storage = vec![
//         Some(Variable::from(1).with_owners(1)),
//         Some(Variable::from(2).with_owners(1)),
//         Some(Variable::from(3).with_owners(1)),
//         Some(Variable::from(4).with_owners(1)),
//     ];
//
//     let storage_len = storage.len();
//
//     let mut variable_collection = Variable::collection(0);
//     variable_collection.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = Stack::from(vec![0, 1, 2, 3]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDC8, storage_len as u8])?;
//
//     assert_eq!(driver.runner.pc, 2);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.gvs.storage.len(), 5);
//
//     let gvs_variable_collection = driver.gvs.storage[4].clone().unwrap();
//
//     assert_eq!(gvs_variable_collection, variable_collection);
//
//     let gvs_collection = &driver.gvs.collections[0];
//     assert_eq!(gvs_collection, &collection);
//
//     Ok(())
// }
//
// #[test]
// fn load_collection_16() -> VMResult<()> {
//     let collection = Collection::Stack(vec![0, 1, 2, 3]);
//     let storage = vec![
//         Some(Variable::from(1).with_owners(1)),
//         Some(Variable::from(2).with_owners(1)),
//         Some(Variable::from(3).with_owners(1)),
//         Some(Variable::from(4).with_owners(1)),
//     ];
//
//     let storage_len = storage.len();
//
//     let mut variable_collection = Variable::collection(0);
//     variable_collection.owners = 1;
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = Stack::from(vec![0, 1, 2, 3]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDC16, storage_len as u8, 0])?;
//
//     assert_eq!(driver.runner.pc, 3);
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.gvs.storage.len(), 5);
//
//     let gvs_variable_collection = driver.gvs.storage[4].clone().unwrap();
//
//     assert_eq!(gvs_variable_collection, variable_collection);
//
//     let gvs_collection = &driver.gvs.collections[0];
//     assert_eq!(gvs_collection, &collection);
//
//     Ok(())
// }
//
// #[test]
// fn store() -> VMResult<()> {
//     let storage = vec![Some(Variable::from(10).with_owners(1))];
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = Stack::from(vec![0]);
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![STR])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     assert_eq!(driver.runner.stack.len(), 1);
//     assert_eq!(driver.runner.stack.get(0).unwrap(), &0);
//
//     Ok(())
// }
//
// #[test]
// fn free_primitive() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1, 2]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE, 3, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 3);
//     assert_eq!(driver.gvs.storage, vec![None, None, None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 3);
//     assert_eq!(driver.gvs.free_storage, vec![2, 1, 0]);
//
//     Ok(())
// }
//
// #[test]
// fn free_primitive_8() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1, 2]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE8, 3])?;
//
//     assert_eq!(driver.runner.pc, 2);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 3);
//     assert_eq!(driver.gvs.storage, vec![None, None, None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 3);
//     assert_eq!(driver.gvs.free_storage, vec![2, 1, 0]);
//
//     Ok(())
// }
//
// #[test]
// fn free_primitive_16() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1, 2]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE16, 3, 0])?;
//
//     assert_eq!(driver.runner.pc, 3);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 3);
//     assert_eq!(driver.gvs.storage, vec![None, None, None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 3);
//     assert_eq!(driver.gvs.free_storage, vec![2, 1, 0]);
//
//     Ok(())
// }
//
// #[test]
// fn free_string() -> VMResult<()> {
//     let storage = vec![Some(Variable::string(0).with_owners(1))];
//     let collections = vec![Collection::String(String::from("Hello World"))];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![0]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE, 1, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 1);
//     assert_eq!(driver.gvs.storage, vec![None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 1);
//     assert_eq!(driver.gvs.free_storage, vec![0]);
//
//     assert_eq!(driver.gvs.collections, vec![Collection::Free]);
//     assert_eq!(driver.gvs.free_collection.len(), 1);
//     assert_eq!(driver.gvs.free_collection, vec![0]);
//
//     Ok(())
// }
//
// #[test]
// fn free_collection() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(1)),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![3]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE, 1, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 4);
//     assert_eq!(driver.gvs.storage, vec![None, None, None, None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 4);
//     assert_eq!(driver.gvs.free_storage, vec![0, 1, 2, 3]);
//
//     assert_eq!(driver.gvs.collections, vec![Collection::Free]);
//     assert_eq!(driver.gvs.free_collection.len(), 1);
//     assert_eq!(driver.gvs.free_collection, vec![0]);
//
//     Ok(())
// }
//
// #[test]
// fn free_collection_matrix() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(1)),
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(1).with_owners(1)),
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(2).with_owners(1)),
//         Some(Variable::collection(3).with_owners(1)),
//     ];
//
//     let collections = vec![
//         Collection::Stack(vec![0, 1, 2]),
//         Collection::Stack(vec![4, 5, 6]),
//         Collection::Stack(vec![8, 9, 10]),
//         Collection::Stack(vec![3, 7, 11]),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![12]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE, 1, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 13);
//     assert_eq!(
//         driver.gvs.storage,
//         vec![
//             None, None, None, None, None, None, None, None, None, None, None, None, None
//         ]
//     );
//
//     assert_eq!(driver.gvs.free_storage.len(), 13);
//     assert_eq!(
//         driver.gvs.free_storage,
//         vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
//     );
//
//     assert_eq!(
//         driver.gvs.collections,
//         vec![
//             Collection::Free,
//             Collection::Free,
//             Collection::Free,
//             Collection::Free
//         ]
//     );
//     assert_eq!(driver.gvs.free_collection.len(), 4);
//     assert_eq!(driver.gvs.free_collection, vec![0, 1, 2, 3]);
//
//     Ok(())
// }
//
// #[test]
// fn clear_acc() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(1)),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let acc = Stack::from(vec![3]);
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CLR])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 4);
//     assert_eq!(driver.gvs.storage, vec![None, None, None, None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 4);
//     assert_eq!(driver.gvs.free_storage, vec![0, 1, 2, 3]);
//
//     assert_eq!(driver.gvs.collections, vec![Collection::Free]);
//     assert_eq!(driver.gvs.free_collection.len(), 1);
//     assert_eq!(driver.gvs.free_collection, vec![0]);
//
//     Ok(())
// }
//
// #[test]
// fn jump_if_false_if_actually_false() -> VMResult<()> {
//     let condition = Variable::from(false).with_owners(1);
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(condition)]), None, None, None);
//     let acc = Stack::from(vec![0]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let jump_offset = 32;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![JZ, jump_offset as u8, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, jump_offset as usize);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn jump_if_false_if_actually_true() -> VMResult<()> {
//     let condition = Variable::from(true).with_owners(1);
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(condition)]), None, None, None);
//     let acc = Stack::from(vec![0]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let jump_offset = 32;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![JZ, jump_offset as u8, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn jump_if_true_if_actually_false() -> VMResult<()> {
//     let condition = Variable::from(false).with_owners(1);
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(condition)]), None, None, None);
//     let acc = Stack::from(vec![0]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let jump_offset = 32;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![JNZ, jump_offset as u8, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn jump_if_true_if_actually_true() -> VMResult<()> {
//     let condition = Variable::from(true).with_owners(1);
//
//     let gvs = KsDriver::gvs_storage(Some(vec![Some(condition)]), None, None, None);
//     let acc = Stack::from(vec![0]);
//
//     let runner = KsDriver::runner_default(Some(acc), None, None, None, None);
//     let jump_offset = 32;
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![JNZ, jump_offset as u8, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, jump_offset as Pointer);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn call() -> VMResult<()> {
//     let storage = vec![Some(Variable::from(Function::from(20u32)).with_owners(1))];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = vec![0];
//     let runner = KsDriver::runner_default(Some(Stack::from(acc)), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CALL, 0, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 20);
//     assert_eq!(driver.runner.call_stack.len(), 1);
//     assert_eq!(driver.runner.call_stack[0].return_pointer, 5);
//     assert_eq!(driver.runner.call_stack[0].stack_pointer, 0);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn call_with_parameters() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(Function::from(20u32)).with_owners(1)),
//         Some(Variable::from(10)),
//         Some(Variable::from(20)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = vec![0, 1, 2];
//     let runner = KsDriver::runner_default(Some(Stack::from(acc)), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CALL, 2, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 20);
//     assert_eq!(driver.runner.call_stack.len(), 1);
//     assert_eq!(driver.runner.call_stack[0].return_pointer, 5);
//     assert_eq!(driver.runner.call_stack[0].stack_pointer, 0);
//
//     assert_eq!(driver.runner.acc.len(), 2);
//
//     Ok(())
// }
//
// #[test]
// fn return_instruction() -> VMResult<()> {
//     let initial_pc = 5usize;
//
//     let call_stack = CallStack::new(0, 0, 0);
//
//     let storage = vec![Some(Variable::from(Function::from(0u32)).with_owners(1))];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let runner =
//         KsDriver::runner_default(None, None, Some(initial_pc), Some(vec![call_stack]), None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![0, 0, 0, 0, 0, RET])?;
//
//     assert_eq!(driver.runner.call_stack.len(), 0);
//     assert_eq!(driver.runner.pc, 0);
//
//     Ok(())
// }
//
// #[test]
// fn load_function_empty() -> VMResult<()> {
//     let function = Variable::from(Function::from(20u32)).with_owners(1);
//
//     let storage = vec![];
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = vec![];
//     let runner = KsDriver::runner_default(Some(Stack::from(acc)), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDFN, 20, 0, 0, 0, 0, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 9);
//     assert_eq!(driver.gvs.storage[0], Some(function));
//
//     assert_eq!(driver.runner.acc.len(), 1);
//
//     println!("{:?}", driver.runner.acc);
//     assert_eq!(driver.runner.acc.get(0), Some(&0));
//
//     Ok(())
// }
//
// #[test]
// fn load_function_capture() -> VMResult<()> {
//     let function = Variable::function(Function::new(20, 0)).with_owners(1);
//
//     let storage = vec![
//         Some(Variable::from(100).with_owners(1)),
//         Some(Variable::from(200).with_owners(1)),
//     ];
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let acc = vec![1, 0];
//     let runner = KsDriver::runner_default(Some(Stack::from(acc)), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDFN, 20, 0, 0, 0, 2, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 9);
//     assert_eq!(driver.gvs.storage[2], Some(function));
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//
//     assert_eq!(driver.gvs.collections.len(), 1);
//     assert_eq!(driver.gvs.collections[0], Collection::Stack(vec![0, 1]));
//
//     Ok(())
// }
//
// #[test]
// fn free_function_with_capture() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::from(Function::new(10, 0)).with_owners(1)),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![3]);
//     let runner = KsDriver::runner_default(None, Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![FREE8, 1])?;
//
//     assert_eq!(driver.runner.pc, 2);
//
//     assert_eq!(driver.runner.stack.len(), 0);
//
//     assert_eq!(driver.gvs.storage.len(), 4);
//     assert_eq!(driver.gvs.storage, vec![None, None, None, None]);
//
//     assert_eq!(driver.gvs.free_storage.len(), 4);
//     assert_eq!(driver.gvs.free_storage, vec![0, 1, 2, 3]);
//
//     assert_eq!(driver.gvs.collections, vec![Collection::Free]);
//     assert_eq!(driver.gvs.free_collection.len(), 1);
//     assert_eq!(driver.gvs.free_collection, vec![0]);
//
//     Ok(())
// }
//
// #[test]
// fn call_stack_should_own_collection() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::from(Function::new(20u32, 0u32)).with_owners(1)),
//     ];
//
//     let collection = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collection), None, None);
//
//     let acc = vec![3];
//     let runner = KsDriver::runner_default(Some(Stack::from(acc)), None, None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![CALL, 0, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 20);
//     assert_eq!(driver.runner.call_stack.len(), 1);
//     assert_eq!(driver.runner.call_stack[0].return_pointer, 5);
//     assert_eq!(driver.runner.call_stack[0].stack_pointer, 0);
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     assert_eq!(driver.gvs.collections.len(), 1);
//     assert_eq!(driver.gvs.collections[0], Collection::Stack(vec![0, 1, 2]));
//
//     Ok(())
// }
//
// #[test]
// fn load_capture() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(Function::new(20u32, 0u32)).with_owners(1)),
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//     ];
//
//     let collection = vec![Collection::Stack(vec![1, 2, 3])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collection), None, None);
//
//     let call_stack = vec![CallStack::new(0, 0, 0)];
//     let runner = KsDriver::runner_default(None, None, None, Some(call_stack), None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDCP, 0, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&1));
//
//     assert_eq!(driver.gvs.collections.len(), 1);
//     assert_eq!(driver.gvs.collections[0], Collection::Stack(vec![1, 2, 3]));
//
//     Ok(())
// }
//
// #[test]
// fn load_capture_8() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(Function::new(20u32, 0u32)).with_owners(1)),
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//     ];
//
//     let collection = vec![Collection::Stack(vec![1, 2, 3])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collection), None, None);
//
//     let call_stack = vec![CallStack::new(0, 0, 0)];
//     let runner = KsDriver::runner_default(None, None, None, Some(call_stack), None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDCP8, 0])?;
//
//     assert_eq!(driver.runner.pc, 2);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&1));
//
//     assert_eq!(driver.gvs.collections.len(), 1);
//     assert_eq!(driver.gvs.collections[0], Collection::Stack(vec![1, 2, 3]));
//
//     Ok(())
// }
//
// #[test]
// fn load_capture_16() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(Function::new(20u32, 0u32)).with_owners(1)),
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//     ];
//
//     let collection = vec![Collection::Stack(vec![1, 2, 3])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collection), None, None);
//
//     let call_stack = vec![CallStack::new(0, 0, 0)];
//     let runner = KsDriver::runner_default(None, None, None, Some(call_stack), None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDCP16, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 3);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&1));
//
//     assert_eq!(driver.gvs.collections.len(), 1);
//     assert_eq!(driver.gvs.collections[0], Collection::Stack(vec![1, 2, 3]));
//
//     Ok(())
// }
//
// #[test]
// fn collection_len() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(2)),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let expected_length = Variable::from(3).with_owners(1);
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![3]);
//     let acc = Stack::from(vec![3]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LEN])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&4));
//
//     assert_eq!(driver.gvs.storage.len(), 5);
//     assert_eq!(driver.gvs.storage[4], Some(expected_length));
//
//     Ok(())
// }
//
// #[test]
// fn collection_len_string() -> VMResult<()> {
//     let storage = vec![Some(Variable::string(0).with_owners(2))];
//
//     let string = String::from("Hello World");
//
//     let collections = vec![Collection::String(string.clone())];
//
//     let expected_length = Variable::from(string.len() as i64).with_owners(1);
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![0]);
//     let acc = Stack::from(vec![0]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LEN])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&1));
//
//     assert_eq!(driver.gvs.storage.len(), 2);
//     assert_eq!(driver.gvs.storage[1], Some(expected_length));
//
//     Ok(())
// }
//
// #[test]
// fn load_from_collection_stack() -> VMResult<()> {
//     let expected_variable = Variable::from(20).with_owners(2);
//
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(expected_variable.clone().with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(2)),
//         Some(Variable::from(1).with_owners(1)),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![3]);
//     let acc = Stack::from(vec![3, 4]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDFC])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&1));
//
//     assert_eq!(driver.gvs.storage.len(), 5);
//     assert_eq!(driver.gvs.storage[1], Some(expected_variable));
//
//     Ok(())
// }
//
// #[test]
// fn load_from_collection_string() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::string(0).with_owners(2)),
//         Some(Variable::from(1).with_owners(1)),
//     ];
//
//     let string = String::from("Hello World");
//     let char = String::from("e");
//
//     let expected_char_variable = Variable::string(1).with_owners(1);
//
//     let collections = vec![Collection::String(string.clone())];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![0]);
//     let acc = Stack::from(vec![0, 1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, None);
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![LDFC])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.runner.acc.len(), 1);
//     assert_eq!(driver.runner.acc.get(0), Some(&1));
//
//     assert_eq!(driver.gvs.storage.len(), 2);
//     assert_eq!(driver.gvs.storage[1], Some(expected_char_variable));
//
//     assert_eq!(driver.gvs.collections.len(), 2);
//     assert_eq!(driver.gvs.collections[1], Collection::String(char));
//
//     Ok(())
// }
//
// #[test]
// fn variable_assign() -> VMResult<()> {
//     let expected_variable = Variable::from(20).with_owners(2);
//
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(expected_variable.clone().with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![1]);
//     let runner = KsDriver::runner_default(
//         Some(acc),
//         Some(stack),
//         None,
//         None,
//         Some(Assign::Variable(0)),
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASN])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.gvs.storage.len(), 2);
//     assert_eq!(
//         driver.gvs.storage[0],
//         Some(expected_variable.clone().with_owners(1))
//     );
//     assert_eq!(
//         driver.gvs.storage[1],
//         Some(expected_variable.with_owners(1))
//     );
//
//     assert_eq!(driver.runner.stack.get(0), Some(&0));
//     assert_eq!(driver.runner.assign, Assign::None);
//
//     Ok(())
// }
//
// #[test]
// fn collection_assign() -> VMResult<()> {
//     let expected_collection = Collection::Stack(vec![0, 1, 2]);
//     let expected_variable = Variable::from(362).with_owners(2);
//
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(2)),
//         Some(expected_variable.clone()),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![3, 4]);
//     let acc = Stack::from(vec![4]);
//     let runner = KsDriver::runner_default(
//         Some(acc),
//         Some(stack),
//         None,
//         None,
//         Some(Assign::Collection(0, 1)),
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASN])?;
//
//     assert_eq!(driver.runner.pc, 1);
//
//     assert_eq!(driver.gvs.storage.len(), 5);
//     assert_eq!(
//         driver.gvs.storage[1],
//         Some(expected_variable.clone().with_owners(1))
//     );
//     assert_eq!(
//         driver.gvs.storage[4],
//         Some(expected_variable.with_owners(1))
//     );
//
//     assert_eq!(driver.gvs.collections[0], expected_collection);
//
//     assert_eq!(driver.runner.assign, Assign::None);
//
//     Ok(())
// }
//
// #[test]
// fn assign_variable() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASV, 0, 0, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 5);
//     assert_eq!(driver.runner.assign, Assign::Variable(0));
//
//     Ok(())
// }
//
// #[test]
// fn assign_variable_8() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASV8, 0])?;
//
//     assert_eq!(driver.runner.pc, 2);
//     assert_eq!(driver.runner.assign, Assign::Variable(0));
//
//     Ok(())
// }
//
// #[test]
// fn assign_variable_16() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASV16, 0, 0])?;
//
//     assert_eq!(driver.runner.pc, 3);
//     assert_eq!(driver.runner.assign, Assign::Variable(0));
//
//     Ok(())
// }
//
// #[test]
// fn assign_collection_from_variable() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(2)),
//         Some(Variable::from(1).with_owners(1)),
//     ];
//
//     let collections = vec![Collection::Stack(vec![0, 1, 2])];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![3]);
//     let acc = Stack::from(vec![4]);
//     let runner = KsDriver::runner_default(
//         Some(acc),
//         Some(stack),
//         None,
//         None,
//         Some(Assign::Variable(0)),
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASC])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.assign, Assign::Collection(0, 1));
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn assign_collection_from_collection() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(10).with_owners(1)),
//         Some(Variable::from(20).with_owners(1)),
//         Some(Variable::from(30).with_owners(1)),
//         Some(Variable::collection(0).with_owners(1)),
//         Some(Variable::from(40).with_owners(1)),
//         Some(Variable::from(50).with_owners(1)),
//         Some(Variable::from(60).with_owners(1)),
//         Some(Variable::collection(1).with_owners(1)),
//         Some(Variable::from(70).with_owners(1)),
//         Some(Variable::from(80).with_owners(1)),
//         Some(Variable::from(90).with_owners(1)),
//         Some(Variable::collection(2).with_owners(1)),
//         Some(Variable::collection(3).with_owners(1)),
//         Some(Variable::from(2).with_owners(1)),
//     ];
//
//     let collections = vec![
//         Collection::Stack(vec![0, 1, 2]),
//         Collection::Stack(vec![4, 5, 6]),
//         Collection::Stack(vec![8, 9, 10]),
//         Collection::Stack(vec![3, 7, 11]),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), Some(collections), None, None);
//
//     let stack = Stack::from(vec![12]);
//     let acc = Stack::from(vec![13]);
//     let runner = KsDriver::runner_default(
//         Some(acc),
//         Some(stack),
//         None,
//         None,
//         Some(Assign::Collection(3, 1)),
//     );
//
//     let driver = KsDriver::runner_configured(runner, gvs, vec![ASC])?;
//
//     assert_eq!(driver.runner.pc, 1);
//     assert_eq!(driver.runner.assign, Assign::Collection(1, 2));
//
//     assert_eq!(driver.runner.acc.len(), 0);
//
//     Ok(())
// }
//
// #[test]
// fn native_call_was_added() -> VMResult<()> {
//     let mut gvs = GVS::new();
//     let mut native_call = None;
//     let mut runner = Runner::new();
//
//     let native_id = 1;
//     let arguments = 5;
//
//     let serializer = Serializer::new(vec![Instruction::CallNative(native_id, arguments)]);
//
//     let instructions = serializer.serialize();
//
//     let vm_helper = VMHelper {
//         instructions: &instructions,
//         gvs: &mut gvs,
//         native_call: &mut native_call,
//         runner_id: 0,
//     };
//
//     runner.run(vm_helper)?;
//
//     assert_eq!(runner.pc, 9);
//
//     assert_eq!(native_call, Some(NativeCall::new(1, 5, 0)));
//
//     Ok(())
// }
//
// #[test]
// fn bw_or() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(6).with_owners(2)),
//         Some(Variable::from(8).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![0, 1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//     let driver = KsDriver::runner_configured(runner, gvs, vec![BWOR])?;
//
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//     assert_eq!(
//         driver.gvs.storage[2],
//         Some(Variable::from(14).with_owners(1))
//     );
//
//     Ok(())
// }
//
// #[test]
// fn bw_and() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(6).with_owners(2)),
//         Some(Variable::from(8).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![0, 1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//     let driver = KsDriver::runner_configured(runner, gvs, vec![BWAND])?;
//
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//     assert_eq!(
//         driver.gvs.storage[2],
//         Some(Variable::from(0).with_owners(1))
//     );
//
//     Ok(())
// }
//
// #[test]
// fn bw_xor() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(6).with_owners(2)),
//         Some(Variable::from(8).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![0, 1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//     let driver = KsDriver::runner_configured(runner, gvs, vec![XOR])?;
//
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//     assert_eq!(
//         driver.gvs.storage[2],
//         Some(Variable::from(14).with_owners(1))
//     );
//
//     Ok(())
// }
//
// #[test]
// fn shift_left() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(2).with_owners(2)),
//         Some(Variable::from(2).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![0, 1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//     let driver = KsDriver::runner_configured(runner, gvs, vec![SHL])?;
//
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//     assert_eq!(
//         driver.gvs.storage[2],
//         Some(Variable::from(8).with_owners(1))
//     );
//
//     Ok(())
// }
//
// #[test]
// fn shift_right() -> VMResult<()> {
//     let storage = vec![
//         Some(Variable::from(16).with_owners(2)),
//         Some(Variable::from(2).with_owners(2)),
//     ];
//
//     let gvs = KsDriver::gvs_storage(Some(storage), None, None, None);
//
//     let stack = Stack::from(vec![0, 1]);
//     let acc = Stack::from(vec![0, 1]);
//     let runner = KsDriver::runner_default(Some(acc), Some(stack), None, None, Some(Assign::None));
//     let driver = KsDriver::runner_configured(runner, gvs, vec![SHR])?;
//
//     assert_eq!(driver.runner.acc.get(0), Some(&2));
//     assert_eq!(
//         driver.gvs.storage[2],
//         Some(Variable::from(4).with_owners(1))
//     );
//
//     Ok(())
// }
