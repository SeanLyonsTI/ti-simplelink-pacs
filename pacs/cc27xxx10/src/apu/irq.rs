#[doc = "Register `IRQ` writer"]
pub type W = crate::W<IrqSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Yes = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Soft0> for bool {
    #[inline(always)]
    fn from(variant: Soft0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT0` writer - Internal. Only to be used through TI provided API."]
pub type Soft0W<'a, REG> = crate::BitWriter<'a, REG, Soft0>;
impl<'a, REG> Soft0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Soft0::Yes)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Soft0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Yes = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Soft1> for bool {
    #[inline(always)]
    fn from(variant: Soft1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT1` writer - Internal. Only to be used through TI provided API."]
pub type Soft1W<'a, REG> = crate::BitWriter<'a, REG, Soft1>;
impl<'a, REG> Soft1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Soft1::Yes)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Soft1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Yes = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Soft2> for bool {
    #[inline(always)]
    fn from(variant: Soft2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT2` writer - Internal. Only to be used through TI provided API."]
pub type Soft2W<'a, REG> = crate::BitWriter<'a, REG, Soft2>;
impl<'a, REG> Soft2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Soft2::Yes)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Soft2::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn soft0(&mut self) -> Soft0W<'_, IrqSpec> {
        Soft0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn soft1(&mut self) -> Soft1W<'_, IrqSpec> {
        Soft1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn soft2(&mut self) -> Soft2W<'_, IrqSpec> {
        Soft2W::new(self, 2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irq::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrqSpec;
impl crate::RegisterSpec for IrqSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`irq::W`](W) writer structure"]
impl crate::Writable for IrqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IRQ to value 0"]
impl crate::Resettable for IrqSpec {}
