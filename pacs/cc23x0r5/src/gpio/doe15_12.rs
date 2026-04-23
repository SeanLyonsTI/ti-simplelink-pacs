#[doc = "Register `DOE15_12` reader"]
pub type R = crate::R<Doe15_12Spec>;
#[doc = "Register `DOE15_12` writer"]
pub type W = crate::W<Doe15_12Spec>;
#[doc = "Data output enable for DIO12\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio12 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio12> for bool {
    #[inline(always)]
    fn from(variant: Dio12) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO12` reader - Data output enable for DIO12"]
pub type Dio12R = crate::BitReader<Dio12>;
impl Dio12R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio12 {
        match self.bits {
            true => Dio12::En,
            false => Dio12::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio12::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio12::Dis
    }
}
#[doc = "Field `DIO12` writer - Data output enable for DIO12"]
pub type Dio12W<'a, REG> = crate::BitWriter<'a, REG, Dio12>;
impl<'a, REG> Dio12W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio12::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio12::Dis)
    }
}
#[doc = "Data output enable for DIO13\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio13 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio13> for bool {
    #[inline(always)]
    fn from(variant: Dio13) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO13` reader - Data output enable for DIO13"]
pub type Dio13R = crate::BitReader<Dio13>;
impl Dio13R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio13 {
        match self.bits {
            true => Dio13::En,
            false => Dio13::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio13::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio13::Dis
    }
}
#[doc = "Field `DIO13` writer - Data output enable for DIO13"]
pub type Dio13W<'a, REG> = crate::BitWriter<'a, REG, Dio13>;
impl<'a, REG> Dio13W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio13::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio13::Dis)
    }
}
#[doc = "Data output enable for DIO14\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio14 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio14> for bool {
    #[inline(always)]
    fn from(variant: Dio14) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO14` reader - Data output enable for DIO14"]
pub type Dio14R = crate::BitReader<Dio14>;
impl Dio14R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio14 {
        match self.bits {
            true => Dio14::En,
            false => Dio14::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio14::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio14::Dis
    }
}
#[doc = "Field `DIO14` writer - Data output enable for DIO14"]
pub type Dio14W<'a, REG> = crate::BitWriter<'a, REG, Dio14>;
impl<'a, REG> Dio14W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio14::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio14::Dis)
    }
}
#[doc = "Data output enable for DIO15\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio15 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio15> for bool {
    #[inline(always)]
    fn from(variant: Dio15) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO15` reader - Data output enable for DIO15"]
pub type Dio15R = crate::BitReader<Dio15>;
impl Dio15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio15 {
        match self.bits {
            true => Dio15::En,
            false => Dio15::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio15::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio15::Dis
    }
}
#[doc = "Field `DIO15` writer - Data output enable for DIO15"]
pub type Dio15W<'a, REG> = crate::BitWriter<'a, REG, Dio15>;
impl<'a, REG> Dio15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio15::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio15::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Data output enable for DIO12"]
    #[inline(always)]
    pub fn dio12(&self) -> Dio12R {
        Dio12R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO13"]
    #[inline(always)]
    pub fn dio13(&self) -> Dio13R {
        Dio13R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data output enable for DIO14"]
    #[inline(always)]
    pub fn dio14(&self) -> Dio14R {
        Dio14R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data output enable for DIO15"]
    #[inline(always)]
    pub fn dio15(&self) -> Dio15R {
        Dio15R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output enable for DIO12"]
    #[inline(always)]
    #[must_use]
    pub fn dio12(&mut self) -> Dio12W<Doe15_12Spec> {
        Dio12W::new(self, 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO13"]
    #[inline(always)]
    #[must_use]
    pub fn dio13(&mut self) -> Dio13W<Doe15_12Spec> {
        Dio13W::new(self, 8)
    }
    #[doc = "Bit 16 - Data output enable for DIO14"]
    #[inline(always)]
    #[must_use]
    pub fn dio14(&mut self) -> Dio14W<Doe15_12Spec> {
        Dio14W::new(self, 16)
    }
    #[doc = "Bit 24 - Data output enable for DIO15"]
    #[inline(always)]
    #[must_use]
    pub fn dio15(&mut self) -> Dio15W<Doe15_12Spec> {
        Dio15W::new(self, 24)
    }
}
#[doc = "Alias register for byte access to DOUT31_0\\[15:12\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe15_12::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe15_12::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Doe15_12Spec;
impl crate::RegisterSpec for Doe15_12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`doe15_12::R`](R) reader structure"]
impl crate::Readable for Doe15_12Spec {}
#[doc = "`write(|w| ..)` method takes [`doe15_12::W`](W) writer structure"]
impl crate::Writable for Doe15_12Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DOE15_12 to value 0"]
impl crate::Resettable for Doe15_12Spec {
    const RESET_VALUE: u32 = 0;
}
