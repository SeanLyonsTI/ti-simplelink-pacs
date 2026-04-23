#[doc = "Register `DOUTTGL31_28` writer"]
pub type W = crate::W<Douttgl31_28Spec>;
#[doc = "Toggles bit DOUT31_0.DIO28\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio28 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio28> for bool {
    #[inline(always)]
    fn from(variant: Dio28) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO28` writer - Toggles bit DOUT31_0.DIO28"]
pub type Dio28W<'a, REG> = crate::BitWriter<'a, REG, Dio28>;
impl<'a, REG> Dio28W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio28::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio28::Noeff)
    }
}
#[doc = "Toggles bit DOUT31_0.DIO29\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio29 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio29> for bool {
    #[inline(always)]
    fn from(variant: Dio29) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO29` writer - Toggles bit DOUT31_0.DIO29"]
pub type Dio29W<'a, REG> = crate::BitWriter<'a, REG, Dio29>;
impl<'a, REG> Dio29W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio29::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio29::Noeff)
    }
}
#[doc = "Toggles bit DOUT31_0.DIO30\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio30 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio30> for bool {
    #[inline(always)]
    fn from(variant: Dio30) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO30` writer - Toggles bit DOUT31_0.DIO30"]
pub type Dio30W<'a, REG> = crate::BitWriter<'a, REG, Dio30>;
impl<'a, REG> Dio30W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio30::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio30::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Toggles bit DOUT31_0.DIO28"]
    #[inline(always)]
    #[must_use]
    pub fn dio28(&mut self) -> Dio28W<Douttgl31_28Spec> {
        Dio28W::new(self, 0)
    }
    #[doc = "Bit 8 - Toggles bit DOUT31_0.DIO29"]
    #[inline(always)]
    #[must_use]
    pub fn dio29(&mut self) -> Dio29W<Douttgl31_28Spec> {
        Dio29W::new(self, 8)
    }
    #[doc = "Bit 16 - Toggles bit DOUT31_0.DIO30"]
    #[inline(always)]
    #[must_use]
    pub fn dio30(&mut self) -> Dio30W<Douttgl31_28Spec> {
        Dio30W::new(self, 16)
    }
}
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[31:28\\]
register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`douttgl31_28::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Douttgl31_28Spec;
impl crate::RegisterSpec for Douttgl31_28Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`douttgl31_28::W`](W) writer structure"]
impl crate::Writable for Douttgl31_28Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DOUTTGL31_28 to value 0"]
impl crate::Resettable for Douttgl31_28Spec {
    const RESET_VALUE: u32 = 0;
}
