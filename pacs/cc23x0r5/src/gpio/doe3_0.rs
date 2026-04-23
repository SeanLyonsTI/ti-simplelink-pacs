#[doc = "Register `DOE3_0` reader"]
pub type R = crate::R<Doe3_0Spec>;
#[doc = "Register `DOE3_0` writer"]
pub type W = crate::W<Doe3_0Spec>;
#[doc = "Data output enable for DIO0\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio0 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio0> for bool {
    #[inline(always)]
    fn from(variant: Dio0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO0` reader - Data output enable for DIO0"]
pub type Dio0R = crate::BitReader<Dio0>;
impl Dio0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio0 {
        match self.bits {
            true => Dio0::En,
            false => Dio0::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio0::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio0::Dis
    }
}
#[doc = "Field `DIO0` writer - Data output enable for DIO0"]
pub type Dio0W<'a, REG> = crate::BitWriter<'a, REG, Dio0>;
impl<'a, REG> Dio0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio0::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio0::Dis)
    }
}
#[doc = "Data output enable for DIO1\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio1 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio1> for bool {
    #[inline(always)]
    fn from(variant: Dio1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO1` reader - Data output enable for DIO1"]
pub type Dio1R = crate::BitReader<Dio1>;
impl Dio1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio1 {
        match self.bits {
            true => Dio1::En,
            false => Dio1::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio1::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio1::Dis
    }
}
#[doc = "Field `DIO1` writer - Data output enable for DIO1"]
pub type Dio1W<'a, REG> = crate::BitWriter<'a, REG, Dio1>;
impl<'a, REG> Dio1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio1::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio1::Dis)
    }
}
#[doc = "Data output enable for DIO2\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio2 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio2> for bool {
    #[inline(always)]
    fn from(variant: Dio2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO2` reader - Data output enable for DIO2"]
pub type Dio2R = crate::BitReader<Dio2>;
impl Dio2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio2 {
        match self.bits {
            true => Dio2::En,
            false => Dio2::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio2::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio2::Dis
    }
}
#[doc = "Field `DIO2` writer - Data output enable for DIO2"]
pub type Dio2W<'a, REG> = crate::BitWriter<'a, REG, Dio2>;
impl<'a, REG> Dio2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio2::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio2::Dis)
    }
}
#[doc = "Data output enable for DIO3\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio3 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio3> for bool {
    #[inline(always)]
    fn from(variant: Dio3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO3` reader - Data output enable for DIO3"]
pub type Dio3R = crate::BitReader<Dio3>;
impl Dio3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio3 {
        match self.bits {
            true => Dio3::En,
            false => Dio3::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio3::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio3::Dis
    }
}
#[doc = "Field `DIO3` writer - Data output enable for DIO3"]
pub type Dio3W<'a, REG> = crate::BitWriter<'a, REG, Dio3>;
impl<'a, REG> Dio3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio3::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio3::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Data output enable for DIO0"]
    #[inline(always)]
    pub fn dio0(&self) -> Dio0R {
        Dio0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO1"]
    #[inline(always)]
    pub fn dio1(&self) -> Dio1R {
        Dio1R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data output enable for DIO2"]
    #[inline(always)]
    pub fn dio2(&self) -> Dio2R {
        Dio2R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data output enable for DIO3"]
    #[inline(always)]
    pub fn dio3(&self) -> Dio3R {
        Dio3R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output enable for DIO0"]
    #[inline(always)]
    #[must_use]
    pub fn dio0(&mut self) -> Dio0W<Doe3_0Spec> {
        Dio0W::new(self, 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO1"]
    #[inline(always)]
    #[must_use]
    pub fn dio1(&mut self) -> Dio1W<Doe3_0Spec> {
        Dio1W::new(self, 8)
    }
    #[doc = "Bit 16 - Data output enable for DIO2"]
    #[inline(always)]
    #[must_use]
    pub fn dio2(&mut self) -> Dio2W<Doe3_0Spec> {
        Dio2W::new(self, 16)
    }
    #[doc = "Bit 24 - Data output enable for DIO3"]
    #[inline(always)]
    #[must_use]
    pub fn dio3(&mut self) -> Dio3W<Doe3_0Spec> {
        Dio3W::new(self, 24)
    }
}
#[doc = "Alias register for byte access to DOE31_0\\[3:0\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe3_0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe3_0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Doe3_0Spec;
impl crate::RegisterSpec for Doe3_0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`doe3_0::R`](R) reader structure"]
impl crate::Readable for Doe3_0Spec {}
#[doc = "`write(|w| ..)` method takes [`doe3_0::W`](W) writer structure"]
impl crate::Writable for Doe3_0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DOE3_0 to value 0"]
impl crate::Resettable for Doe3_0Spec {
    const RESET_VALUE: u32 = 0;
}
