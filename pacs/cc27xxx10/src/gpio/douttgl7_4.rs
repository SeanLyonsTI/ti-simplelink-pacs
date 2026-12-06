#[doc = "Register `DOUTTGL7_4` writer"]
pub type W = crate::W<Douttgl7_4Spec>;
#[doc = "Toggles bit DOUT31_0.DIO4\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio4 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio4> for bool {
    #[inline(always)]
    fn from(variant: Dio4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO4` writer - Toggles bit DOUT31_0.DIO4"]
pub type Dio4W<'a, REG> = crate::BitWriter<'a, REG, Dio4>;
impl<'a, REG> Dio4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio4::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio4::Noeff)
    }
}
#[doc = "Toggles bit DOUT31_0.DIO5\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio5 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio5> for bool {
    #[inline(always)]
    fn from(variant: Dio5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO5` writer - Toggles bit DOUT31_0.DIO5"]
pub type Dio5W<'a, REG> = crate::BitWriter<'a, REG, Dio5>;
impl<'a, REG> Dio5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio5::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio5::Noeff)
    }
}
#[doc = "Toggles bit DOUT31_0.DIO6\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio6 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio6> for bool {
    #[inline(always)]
    fn from(variant: Dio6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO6` writer - Toggles bit DOUT31_0.DIO6"]
pub type Dio6W<'a, REG> = crate::BitWriter<'a, REG, Dio6>;
impl<'a, REG> Dio6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio6::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio6::Noeff)
    }
}
#[doc = "Toggles bit DOUT31_0.DIO7\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio7 {
    #[doc = "1: Toggle"]
    Toggle = 1,
    #[doc = "0: No effect"]
    Noeff = 0,
}
impl From<Dio7> for bool {
    #[inline(always)]
    fn from(variant: Dio7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO7` writer - Toggles bit DOUT31_0.DIO7"]
pub type Dio7W<'a, REG> = crate::BitWriter<'a, REG, Dio7>;
impl<'a, REG> Dio7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Toggle"]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut crate::W<REG> {
        self.variant(Dio7::Toggle)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dio7::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - Toggles bit DOUT31_0.DIO4"]
    #[inline(always)]
    pub fn dio4(&mut self) -> Dio4W<'_, Douttgl7_4Spec> {
        Dio4W::new(self, 0)
    }
    #[doc = "Bit 8 - Toggles bit DOUT31_0.DIO5"]
    #[inline(always)]
    pub fn dio5(&mut self) -> Dio5W<'_, Douttgl7_4Spec> {
        Dio5W::new(self, 8)
    }
    #[doc = "Bit 16 - Toggles bit DOUT31_0.DIO6"]
    #[inline(always)]
    pub fn dio6(&mut self) -> Dio6W<'_, Douttgl7_4Spec> {
        Dio6W::new(self, 16)
    }
    #[doc = "Bit 24 - Toggles bit DOUT31_0.DIO7"]
    #[inline(always)]
    pub fn dio7(&mut self) -> Dio7W<'_, Douttgl7_4Spec> {
        Dio7W::new(self, 24)
    }
}
#[doc = "Alias regiser to toggle the corresponding bits of DOUT31_0\\[7:4\\] register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`douttgl7_4::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Douttgl7_4Spec;
impl crate::RegisterSpec for Douttgl7_4Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`douttgl7_4::W`](W) writer structure"]
impl crate::Writable for Douttgl7_4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DOUTTGL7_4 to value 0"]
impl crate::Resettable for Douttgl7_4Spec {}
