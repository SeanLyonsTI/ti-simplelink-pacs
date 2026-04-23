#[doc = "Register `DOE23_20` reader"]
pub type R = crate::R<Doe23_20Spec>;
#[doc = "Register `DOE23_20` writer"]
pub type W = crate::W<Doe23_20Spec>;
#[doc = "Data output enable for DIO20\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio20 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio20> for bool {
    #[inline(always)]
    fn from(variant: Dio20) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO20` reader - Data output enable for DIO20"]
pub type Dio20R = crate::BitReader<Dio20>;
impl Dio20R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio20 {
        match self.bits {
            true => Dio20::En,
            false => Dio20::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio20::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio20::Dis
    }
}
#[doc = "Field `DIO20` writer - Data output enable for DIO20"]
pub type Dio20W<'a, REG> = crate::BitWriter<'a, REG, Dio20>;
impl<'a, REG> Dio20W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio20::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio20::Dis)
    }
}
#[doc = "Data output enable for DIO21\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio21 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio21> for bool {
    #[inline(always)]
    fn from(variant: Dio21) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO21` reader - Data output enable for DIO21"]
pub type Dio21R = crate::BitReader<Dio21>;
impl Dio21R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio21 {
        match self.bits {
            true => Dio21::En,
            false => Dio21::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio21::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio21::Dis
    }
}
#[doc = "Field `DIO21` writer - Data output enable for DIO21"]
pub type Dio21W<'a, REG> = crate::BitWriter<'a, REG, Dio21>;
impl<'a, REG> Dio21W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio21::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio21::Dis)
    }
}
#[doc = "Data output enable for DIO22\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio22 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio22> for bool {
    #[inline(always)]
    fn from(variant: Dio22) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO22` reader - Data output enable for DIO22"]
pub type Dio22R = crate::BitReader<Dio22>;
impl Dio22R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio22 {
        match self.bits {
            true => Dio22::En,
            false => Dio22::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio22::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio22::Dis
    }
}
#[doc = "Field `DIO22` writer - Data output enable for DIO22"]
pub type Dio22W<'a, REG> = crate::BitWriter<'a, REG, Dio22>;
impl<'a, REG> Dio22W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio22::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio22::Dis)
    }
}
#[doc = "Data output enable for DIO23\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio23 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio23> for bool {
    #[inline(always)]
    fn from(variant: Dio23) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO23` reader - Data output enable for DIO23"]
pub type Dio23R = crate::BitReader<Dio23>;
impl Dio23R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio23 {
        match self.bits {
            true => Dio23::En,
            false => Dio23::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio23::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio23::Dis
    }
}
#[doc = "Field `DIO23` writer - Data output enable for DIO23"]
pub type Dio23W<'a, REG> = crate::BitWriter<'a, REG, Dio23>;
impl<'a, REG> Dio23W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio23::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio23::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Data output enable for DIO20"]
    #[inline(always)]
    pub fn dio20(&self) -> Dio20R {
        Dio20R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO21"]
    #[inline(always)]
    pub fn dio21(&self) -> Dio21R {
        Dio21R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data output enable for DIO22"]
    #[inline(always)]
    pub fn dio22(&self) -> Dio22R {
        Dio22R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data output enable for DIO23"]
    #[inline(always)]
    pub fn dio23(&self) -> Dio23R {
        Dio23R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output enable for DIO20"]
    #[inline(always)]
    #[must_use]
    pub fn dio20(&mut self) -> Dio20W<Doe23_20Spec> {
        Dio20W::new(self, 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO21"]
    #[inline(always)]
    #[must_use]
    pub fn dio21(&mut self) -> Dio21W<Doe23_20Spec> {
        Dio21W::new(self, 8)
    }
    #[doc = "Bit 16 - Data output enable for DIO22"]
    #[inline(always)]
    #[must_use]
    pub fn dio22(&mut self) -> Dio22W<Doe23_20Spec> {
        Dio22W::new(self, 16)
    }
    #[doc = "Bit 24 - Data output enable for DIO23"]
    #[inline(always)]
    #[must_use]
    pub fn dio23(&mut self) -> Dio23W<Doe23_20Spec> {
        Dio23W::new(self, 24)
    }
}
#[doc = "Alias register for byte access to DOUT31_0\\[23:20\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe23_20::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe23_20::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Doe23_20Spec;
impl crate::RegisterSpec for Doe23_20Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`doe23_20::R`](R) reader structure"]
impl crate::Readable for Doe23_20Spec {}
#[doc = "`write(|w| ..)` method takes [`doe23_20::W`](W) writer structure"]
impl crate::Writable for Doe23_20Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DOE23_20 to value 0"]
impl crate::Resettable for Doe23_20Spec {
    const RESET_VALUE: u32 = 0;
}
