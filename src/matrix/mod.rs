use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy)]
pub struct Matrix<const M: usize, const N: usize> {
    rows: [[f64; N]; M],
}

impl<const M: usize, const N: usize> Default for Matrix<M, N> {
    fn default() -> Self {
        Self {
            rows: [[0.0; N]; M],
        }
    }
}

impl<const M: usize, const N: usize> Matrix<M, N> {
    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.rows[i][j]
    }

    pub fn set(&mut self, i: usize, j: usize, value: f64) {
        self.rows[i][j] = value;
    }

    pub fn transpose(&self) -> Matrix<N, M> {
        let mut m = Matrix::<N, M>::default();

        for i in 0..N {
            for j in 0..M {
                m.rows[i][j] = self.rows[j][i];
            }
        }

        m
    }
}

impl<const M: usize, const N: usize> Add for Matrix<M, N> {
    // Add trait defines the output type of the + operation;
    // using self as Rhs ensure boths operands have identical matrix dimensions;
    // thus is verified in compile time

    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        let mut m = Self::default();

        for (i, row) in m.rows.iter_mut().enumerate() {
            for (j, element) in row.iter_mut().enumerate() {
                *element = self.rows[i][j] + other.rows[i][j];
            }
        }

        m
    }
}

impl<const M: usize, const N: usize> Sub for Matrix<M, N> {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        let mut m = Self::default();

        for (i, row) in m.rows.iter_mut().enumerate() {
            for (j, element) in row.iter_mut().enumerate() {
                *element = self.rows[i][j] - other.rows[i][j];
            }
        }

        m
    }
}

impl<const M: usize, const N: usize, const P: usize> Mul<Matrix<N, P>> for Matrix<M, N> {
    // mul operation A_mxn * B_nxp = M_mxp

    type Output = Matrix<M, P>;

    fn mul(self, other: Matrix<N, P>) -> Matrix<M, P> {
        let mut m = Matrix::default();
        for i in 0..M {
            for j in 0..P {
                for k in 0..N {
                    m.rows[i][j] += self.rows[i][k] * other.rows[k][j];
                }
            }
        }

        m
    }
}

impl<const M: usize> Matrix<M, M> {
    pub fn identity() -> Self {
        let mut m = Self::default();

        for (i, element) in m.rows.iter_mut().enumerate() {
            element[i] = 1.0;
        }

        m
    }
}
