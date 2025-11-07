use std::ops;

#[derive(Debug, Clone)]
pub struct Complex(pub i64, pub i64);

impl ops::Add<Complex> for Complex {
    type Output = Complex;

    fn add(self, rhs: Complex) -> Complex {
        Complex(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl ops::Mul<Complex> for Complex {
    type Output = Complex;

    fn mul(self, rhs: Complex) -> Complex {
        let (x1, y1) = (self.0, self.1);
        let (x2, y2) = (rhs.0, rhs.1);

        Complex(x1 * x2 - y1 * y2, x1 * y2 + y1 * x2)
    }
}

impl ops::Div<Complex> for Complex {
    type Output = Complex;

    fn div(self, rhs: Complex) -> Complex {
        Complex(self.0 / rhs.0, self.1 / rhs.1)
    }
}

impl ops::Add<&Complex> for &Complex {
    type Output = Complex;

    fn add(self, rhs: &Complex) -> Complex {
        Complex(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl ops::Mul<&Complex> for &Complex {
    type Output = Complex;

    fn mul(self, rhs: &Complex) -> Complex {
        let (x1, y1) = (self.0, self.1);
        let (x2, y2) = (rhs.0, rhs.1);

        Complex(x1 * x2 - y1 * y2, x1 * y2 + y1 * x2)
    }
}

impl ops::Div<&Complex> for &Complex {
    type Output = Complex;

    fn div(self, rhs: &Complex) -> Complex {
        Complex(self.0 / rhs.0, self.1 / rhs.1)
    }
}

impl Complex {
    pub fn wrapping_mul(&self, rhs: &Complex) -> Complex {
        let (x1, y1) = (self.0, self.1);
        let (x2, y2) = (rhs.0, rhs.1);

        let x = x1.wrapping_mul(x2).wrapping_sub(y1.wrapping_mul(y2));
        let y = x1.wrapping_mul(y2).wrapping_add(y1.wrapping_mul(x2));
        Complex(x, y)
    }

    pub fn wrapping_add(&self, rhs: &Complex) -> Complex {
        let x = self.0.wrapping_add(rhs.0);
        let y = self.1.wrapping_add(rhs.1);
        Complex(x, y)
    }
}
