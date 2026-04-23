#[doc = "Register `CLKENSET0` writer"]
pub type W = crate::W<Clkenset0Spec>;
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpio {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Gpio> for bool {
    #[inline(always)]
    fn from(variant: Gpio) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPIO` writer - Configure IP clock enable"]
pub type GpioW<'a, REG> = crate::BitWriter<'a, REG, Gpio>;
impl<'a, REG> GpioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Gpio::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Gpio::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lrfd {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Lrfd> for bool {
    #[inline(always)]
    fn from(variant: Lrfd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LRFD` writer - Configure IP clock enable"]
pub type LrfdW<'a, REG> = crate::BitWriter<'a, REG, Lrfd>;
impl<'a, REG> LrfdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Lrfd::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Lrfd::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uart0 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Uart0> for bool {
    #[inline(always)]
    fn from(variant: Uart0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UART0` writer - Configure IP clock enable"]
pub type Uart0W<'a, REG> = crate::BitWriter<'a, REG, Uart0>;
impl<'a, REG> Uart0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Uart0::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Uart0::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uart1 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Uart1> for bool {
    #[inline(always)]
    fn from(variant: Uart1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UART1` writer - Configure IP clock enable"]
pub type Uart1W<'a, REG> = crate::BitWriter<'a, REG, Uart1>;
impl<'a, REG> Uart1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Uart1::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Uart1::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2c0 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<I2c0> for bool {
    #[inline(always)]
    fn from(variant: I2c0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2C0` writer - Configure IP clock enable"]
pub type I2c0W<'a, REG> = crate::BitWriter<'a, REG, I2c0>;
impl<'a, REG> I2c0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(I2c0::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(I2c0::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spi0 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Spi0> for bool {
    #[inline(always)]
    fn from(variant: Spi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPI0` writer - Configure IP clock enable"]
pub type Spi0W<'a, REG> = crate::BitWriter<'a, REG, Spi0>;
impl<'a, REG> Spi0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Spi0::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Spi0::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spi1 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Spi1> for bool {
    #[inline(always)]
    fn from(variant: Spi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPI1` writer - Configure IP clock enable"]
pub type Spi1W<'a, REG> = crate::BitWriter<'a, REG, Spi1>;
impl<'a, REG> Spi1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Spi1::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Spi1::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adc0 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Adc0> for bool {
    #[inline(always)]
    fn from(variant: Adc0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADC0` writer - Configure IP clock enable"]
pub type Adc0W<'a, REG> = crate::BitWriter<'a, REG, Adc0>;
impl<'a, REG> Adc0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Adc0::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Adc0::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laes {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Laes> for bool {
    #[inline(always)]
    fn from(variant: Laes) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LAES` writer - Configure IP clock enable"]
pub type LaesW<'a, REG> = crate::BitWriter<'a, REG, Laes>;
impl<'a, REG> LaesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Laes::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Laes::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dma {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Dma> for bool {
    #[inline(always)]
    fn from(variant: Dma) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA` writer - Configure IP clock enable"]
pub type DmaW<'a, REG> = crate::BitWriter<'a, REG, Dma>;
impl<'a, REG> DmaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Dma::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Dma::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2s {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<I2s> for bool {
    #[inline(always)]
    fn from(variant: I2s) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `I2S` writer - Configure IP clock enable"]
pub type I2sW<'a, REG> = crate::BitWriter<'a, REG, I2s>;
impl<'a, REG> I2sW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(I2s::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(I2s::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt0 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Lgpt0> for bool {
    #[inline(always)]
    fn from(variant: Lgpt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT0` writer - Configure IP clock enable"]
pub type Lgpt0W<'a, REG> = crate::BitWriter<'a, REG, Lgpt0>;
impl<'a, REG> Lgpt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt0::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt0::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt1 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Lgpt1> for bool {
    #[inline(always)]
    fn from(variant: Lgpt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT1` writer - Configure IP clock enable"]
pub type Lgpt1W<'a, REG> = crate::BitWriter<'a, REG, Lgpt1>;
impl<'a, REG> Lgpt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt1::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt1::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt2 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Lgpt2> for bool {
    #[inline(always)]
    fn from(variant: Lgpt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT2` writer - Configure IP clock enable"]
pub type Lgpt2W<'a, REG> = crate::BitWriter<'a, REG, Lgpt2>;
impl<'a, REG> Lgpt2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt2::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt2::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lgpt3 {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Lgpt3> for bool {
    #[inline(always)]
    fn from(variant: Lgpt3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LGPT3` writer - Configure IP clock enable"]
pub type Lgpt3W<'a, REG> = crate::BitWriter<'a, REG, Lgpt3>;
impl<'a, REG> Lgpt3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt3::ClkSet)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Lgpt3::ClkUnchgd)
    }
}
impl W {
    #[doc = "Bit 0 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn gpio(&mut self) -> GpioW<Clkenset0Spec> {
        GpioW::new(self, 0)
    }
    #[doc = "Bit 1 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn lrfd(&mut self) -> LrfdW<Clkenset0Spec> {
        LrfdW::new(self, 1)
    }
    #[doc = "Bit 2 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn uart0(&mut self) -> Uart0W<Clkenset0Spec> {
        Uart0W::new(self, 2)
    }
    #[doc = "Bit 3 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn uart1(&mut self) -> Uart1W<Clkenset0Spec> {
        Uart1W::new(self, 3)
    }
    #[doc = "Bit 6 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn i2c0(&mut self) -> I2c0W<Clkenset0Spec> {
        I2c0W::new(self, 6)
    }
    #[doc = "Bit 10 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn spi0(&mut self) -> Spi0W<Clkenset0Spec> {
        Spi0W::new(self, 10)
    }
    #[doc = "Bit 11 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn spi1(&mut self) -> Spi1W<Clkenset0Spec> {
        Spi1W::new(self, 11)
    }
    #[doc = "Bit 14 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn adc0(&mut self) -> Adc0W<Clkenset0Spec> {
        Adc0W::new(self, 14)
    }
    #[doc = "Bit 16 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn laes(&mut self) -> LaesW<Clkenset0Spec> {
        LaesW::new(self, 16)
    }
    #[doc = "Bit 17 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn dma(&mut self) -> DmaW<Clkenset0Spec> {
        DmaW::new(self, 17)
    }
    #[doc = "Bit 20 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn i2s(&mut self) -> I2sW<Clkenset0Spec> {
        I2sW::new(self, 20)
    }
    #[doc = "Bit 27 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn lgpt0(&mut self) -> Lgpt0W<Clkenset0Spec> {
        Lgpt0W::new(self, 27)
    }
    #[doc = "Bit 28 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn lgpt1(&mut self) -> Lgpt1W<Clkenset0Spec> {
        Lgpt1W::new(self, 28)
    }
    #[doc = "Bit 29 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn lgpt2(&mut self) -> Lgpt2W<Clkenset0Spec> {
        Lgpt2W::new(self, 29)
    }
    #[doc = "Bit 30 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn lgpt3(&mut self) -> Lgpt3W<Clkenset0Spec> {
        Lgpt3W::new(self, 30)
    }
}
#[doc = "Clock Enable Set Register 0. This register enables IP clocks in the system. Used to set the corresponding fields in CLKCFG0 to 1.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clkenset0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkenset0Spec;
impl crate::RegisterSpec for Clkenset0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clkenset0::W`](W) writer structure"]
impl crate::Writable for Clkenset0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLKENSET0 to value 0"]
impl crate::Resettable for Clkenset0Spec {
    const RESET_VALUE: u32 = 0;
}
