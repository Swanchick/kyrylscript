macro_rules! operation {
    ($operation:ident, $instruction:expr, $op:tt) => {
        paste! {
            #[test]
            fn [<$operation _int_int>]() -> VMResult<()> {
                let int_left = 10;
                let int_right = 10;

                let variable_left = Variable::from(int_left);
                let variable_right = Variable::from(int_right);
                let variable_result = Variable::from(int_left $op int_right);
                RunnerDriverNew::operation_test(variable_left, variable_right, variable_result, $instruction)?;

                Ok(())
            }
        }
        paste! {
            #[test]
            fn [<$operation _int_float>]() -> VMResult<()> {
                let int_left = 10;
                let float_right = 3.14;

                let variable_left = Variable::from(int_left);
                let variable_right = Variable::from(float_right);
                let variable_result = Variable::from((int_left as f64) $op float_right);

                RunnerDriverNew::operation_test(variable_left, variable_right, variable_result, $instruction)?;

                Ok(())
            }
        }

        paste! {
            #[test]
            fn [<$operation _float_int>]() -> VMResult<()> {
                let float_left = 3.14;
                let int_right = 10;

                let variable_left = Variable::from(float_left);
                let variable_right = Variable::from(int_right);
                let variable_result = Variable::from(float_left $op (int_right as f64));


                RunnerDriverNew::operation_test(variable_left, variable_right, variable_result, $instruction)?;

                Ok(())
            }
        }

        paste! {
            #[test]
            fn [<$operation _float_float>]() -> VMResult<()> {
                let float_left = 3.14;
                let float_right = 1.23;

                let variable_left = Variable::from(float_left);
                let variable_right = Variable::from(float_right);

                let variable_result = Variable::from(float_left $op float_right);


                RunnerDriverNew::operation_test(variable_left, variable_right, variable_result, $instruction)?;

                Ok(())
            }
        }
    };
}

pub(crate) use operation;
