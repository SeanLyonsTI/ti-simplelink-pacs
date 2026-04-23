#[doc = "Register `CLKCFG0` reader"]
pub type R = crate::R<Clkcfg0Spec>;
#[doc = "IP clock configuration\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpio {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Gpio> for bool {
    #[inline(always)]
    fn from(variant: Gpio) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPIO` reader - IP clock configuration"]
pub type GpioR = crate::BitReader<Gpio>;
impl GpioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpio {
        match self.bits {
            true => Gpio::ClkEn,
            false => Gpio::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Gpio::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Gpio::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lrfd {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Lrfd> for bool {
    #[inline(always)]
    fn from(variant: Lrfd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LRFD` reader - IP clock configuration"]
pub type LrfdR = crate::BitReader<Lrfd>;
impl LrfdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lrfd {
        match self.bits {
            true => Lrfd::ClkEn,
            false => Lrfd::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Lrfd::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Lrfd::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uart0 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Uart0> for bool {
    #[inline(always)]
    fn from(variant: Uart0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UART0` reader - IP clock configuration"]
pub type Uart0R = crate::BitReader<Uart0>;
impl Uart0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Uart0 {
        match self.bits {
            true => Uart0::ClkEn,
            false => Uart0::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Uart0::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Uart0::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uart1 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Uart1> for bool {
    #[inline(always)]
    fn from(variant: Uart1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UART1` reader - IP clock configuration"]
pub type Uart1R = crate::BitReader<Uart1>;
impl Uart1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Uart1 {
        match self.bits {
            true => Uart1::ClkEn,
            false => Uart1::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Uart1::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Uart1::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2c0 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<I2c0> for bool {
    #[inline(always)]
    fn from(variant: I2c0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2C0` reader - IP clock configuration"]
pub type I2c0R = crate::BitReader<I2c0>;
impl I2c0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2c0 {
        match self.bits {
            true => I2c0::ClkEn,
            false => I2c0::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == I2c0::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == I2c0::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spi0 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Spi0> for bool {
    #[inline(always)]
    fn from(variant: Spi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPI0` reader - IP clock configuration"]
pub type Spi0R = crate::BitReader<Spi0>;
impl Spi0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spi0 {
        match self.bits {
            true => Spi0::ClkEn,
            false => Spi0::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Spi0::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Spi0::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spi1 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Spi1> for bool {
    #[inline(always)]
    fn from(variant: Spi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPI1` reader - IP clock configuration"]
pub type Spi1R = crate::BitReader<Spi1>;
impl Spi1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spi1 {
        match self.bits {
            true => Spi1::ClkEn,
            false => Spi1::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Spi1::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Spi1::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adc0 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Adc0> for bool {
    #[inline(always)]
    fn from(variant: Adc0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADC0` reader - IP clock configuration"]
pub type Adc0R = crate::BitReader<Adc0>;
impl Adc0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adc0 {
        match self.bits {
            true => Adc0::ClkEn,
            false => Adc0::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Adc0::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Adc0::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laes {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Laes> for bool {
    #[inline(always)]
    fn from(variant: Laes) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LAES` reader - IP clock configuration"]
pub type LaesR = crate::BitReader<Laes>;
impl LaesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Laes {
        match self.bits {
            true => Laes::ClkEn,
            false => Laes::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Laes::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Laes::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dma {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Dma> for bool {
    #[inline(always)]
    fn from(variant: Dma) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA` reader - IP clock configuration"]
pub type DmaR = crate::BitReader<Dma>;
impl DmaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dma {
        match self.bits {
            true => Dma::ClkEn,
            false => Dma::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Dma::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Dma::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2s {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<I2s> for bool {
    #[inline(always)]
    fn from(variant: I2s) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2S` reader - IP clock configuration"]
pub type I2sR = crate::BitReader<I2s>;
impl I2sR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2s {
        match self.bits {
            true => I2s::ClkEn,
            false => I2s::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == I2s::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == I2s::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt0 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Lgpt0> for bool {
    #[inline(always)]
    fn from(variant: Lgpt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT0` reader - IP clock configuration"]
pub type Lgpt0R = crate::BitReader<Lgpt0>;
impl Lgpt0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lgpt0 {
        match self.bits {
            true => Lgpt0::ClkEn,
            false => Lgpt0::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Lgpt0::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Lgpt0::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt1 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Lgpt1> for bool {
    #[inline(always)]
    fn from(variant: Lgpt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT1` reader - IP clock configuration"]
pub type Lgpt1R = crate::BitReader<Lgpt1>;
impl Lgpt1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lgpt1 {
        match self.bits {
            true => Lgpt1::ClkEn,
            false => Lgpt1::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Lgpt1::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Lgpt1::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt2 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Lgpt2> for bool {
    #[inline(always)]
    fn from(variant: Lgpt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT2` reader - IP clock configuration"]
pub type Lgpt2R = crate::BitReader<Lgpt2>;
impl Lgpt2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lgpt2 {
        match self.bits {
            true => Lgpt2::ClkEn,
            false => Lgpt2::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Lgpt2::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Lgpt2::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt3 {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Lgpt3> for bool {
    #[inline(always)]
    fn from(variant: Lgpt3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT3` reader - IP clock configuration"]
pub type Lgpt3R = crate::BitReader<Lgpt3>;
impl Lgpt3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lgpt3 {
        match self.bits {
            true => Lgpt3::ClkEn,
            false => Lgpt3::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Lgpt3::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Lgpt3::ClkDis
    }
}
impl R {
    #[doc = "Bit 0 - IP clock configuration"]
    #[inline(always)]
    pub fn gpio(&self) -> GpioR {
        GpioR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - IP clock configuration"]
    #[inline(always)]
    pub fn lrfd(&self) -> LrfdR {
        LrfdR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - IP clock configuration"]
    #[inline(always)]
    pub fn uart0(&self) -> Uart0R {
        Uart0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - IP clock configuration"]
    #[inline(always)]
    pub fn uart1(&self) -> Uart1R {
        Uart1R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6 - IP clock configuration"]
    #[inline(always)]
    pub fn i2c0(&self) -> I2c0R {
        I2c0R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 10 - IP clock configuration"]
    #[inline(always)]
    pub fn spi0(&self) -> Spi0R {
        Spi0R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - IP clock configuration"]
    #[inline(always)]
    pub fn spi1(&self) -> Spi1R {
        Spi1R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - IP clock configuration"]
    #[inline(always)]
    pub fn adc0(&self) -> Adc0R {
        Adc0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - IP clock configuration"]
    #[inline(always)]
    pub fn laes(&self) -> LaesR {
        LaesR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - IP clock configuration"]
    #[inline(always)]
    pub fn dma(&self) -> DmaR {
        DmaR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 20 - IP clock configuration"]
    #[inline(always)]
    pub fn i2s(&self) -> I2sR {
        I2sR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 27 - IP clock configuration"]
    #[inline(always)]
    pub fn lgpt0(&self) -> Lgpt0R {
        Lgpt0R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - IP clock configuration"]
    #[inline(always)]
    pub fn lgpt1(&self) -> Lgpt1R {
        Lgpt1R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - IP clock configuration"]
    #[inline(always)]
    pub fn lgpt2(&self) -> Lgpt2R {
        Lgpt2R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - IP clock configuration"]
    #[inline(always)]
    pub fn lgpt3(&self) -> Lgpt3R {
        Lgpt3R::new(((self.bits >> 30) & 1) != 0)
    }
}
#[doc = "Clock Configuration Register 0. This register shows the IP clock configuration for the system. The configuration is updated through CLKENSET0 and CLKENCLR0.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`clkcfg0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkcfg0Spec;
impl crate::RegisterSpec for Clkcfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkcfg0::R`](R) reader structure"]
impl crate::Readable for Clkcfg0Spec {}
#[doc = "`reset()` method sets CLKCFG0 to value 0x01"]
impl crate::Resettable for Clkcfg0Spec {
    const RESET_VALUE: u32 = 0x01;
}
