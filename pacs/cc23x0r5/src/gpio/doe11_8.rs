#[doc = "Register `DOE11_8` reader"]
pub type R = crate::R<Doe11_8Spec>;
#[doc = "Register `DOE11_8` writer"]
pub type W = crate::W<Doe11_8Spec>;
#[doc = "Data output enable for DIO8\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio8 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio8> for bool {
    #[inline(always)]
    fn from(variant: Dio8) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO8` reader - Data output enable for DIO8"]
pub type Dio8R = crate::BitReader<Dio8>;
impl Dio8R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio8 {
        match self.bits {
            true => Dio8::En,
            false => Dio8::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio8::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio8::Dis
    }
}
#[doc = "Field `DIO8` writer - Data output enable for DIO8"]
pub type Dio8W<'a, REG> = crate::BitWriter<'a, REG, Dio8>;
impl<'a, REG> Dio8W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio8::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio8::Dis)
    }
}
#[doc = "Data output enable for DIO9\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio9 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio9> for bool {
    #[inline(always)]
    fn from(variant: Dio9) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO9` reader - Data output enable for DIO9"]
pub type Dio9R = crate::BitReader<Dio9>;
impl Dio9R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio9 {
        match self.bits {
            true => Dio9::En,
            false => Dio9::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio9::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio9::Dis
    }
}
#[doc = "Field `DIO9` writer - Data output enable for DIO9"]
pub type Dio9W<'a, REG> = crate::BitWriter<'a, REG, Dio9>;
impl<'a, REG> Dio9W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio9::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio9::Dis)
    }
}
#[doc = "Data output enable for DIO10\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio10 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio10> for bool {
    #[inline(always)]
    fn from(variant: Dio10) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO10` reader - Data output enable for DIO10"]
pub type Dio10R = crate::BitReader<Dio10>;
impl Dio10R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio10 {
        match self.bits {
            true => Dio10::En,
            false => Dio10::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio10::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio10::Dis
    }
}
#[doc = "Field `DIO10` writer - Data output enable for DIO10"]
pub type Dio10W<'a, REG> = crate::BitWriter<'a, REG, Dio10>;
impl<'a, REG> Dio10W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio10::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio10::Dis)
    }
}
#[doc = "Data output enable for DIO11\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio11 {
    #[doc = "1: Output enabled"]
    En = 1,
    #[doc = "0: Output disabled"]
    Dis = 0,
}
impl From<Dio11> for bool {
    #[inline(always)]
    fn from(variant: Dio11) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO11` reader - Data output enable for DIO11"]
pub type Dio11R = crate::BitReader<Dio11>;
impl Dio11R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio11 {
        match self.bits {
            true => Dio11::En,
            false => Dio11::Dis,
        }
    }
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dio11::En
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dio11::Dis
    }
}
#[doc = "Field `DIO11` writer - Data output enable for DIO11"]
pub type Dio11W<'a, REG> = crate::BitWriter<'a, REG, Dio11>;
impl<'a, REG> Dio11W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Output enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dio11::En)
    }
    #[doc = "Output disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dio11::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Data output enable for DIO8"]
    #[inline(always)]
    pub fn dio8(&self) -> Dio8R {
        Dio8R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO9"]
    #[inline(always)]
    pub fn dio9(&self) -> Dio9R {
        Dio9R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data output enable for DIO10"]
    #[inline(always)]
    pub fn dio10(&self) -> Dio10R {
        Dio10R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24 - Data output enable for DIO11"]
    #[inline(always)]
    pub fn dio11(&self) -> Dio11R {
        Dio11R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Data output enable for DIO8"]
    #[inline(always)]
    #[must_use]
    pub fn dio8(&mut self) -> Dio8W<Doe11_8Spec> {
        Dio8W::new(self, 0)
    }
    #[doc = "Bit 8 - Data output enable for DIO9"]
    #[inline(always)]
    #[must_use]
    pub fn dio9(&mut self) -> Dio9W<Doe11_8Spec> {
        Dio9W::new(self, 8)
    }
    #[doc = "Bit 16 - Data output enable for DIO10"]
    #[inline(always)]
    #[must_use]
    pub fn dio10(&mut self) -> Dio10W<Doe11_8Spec> {
        Dio10W::new(self, 16)
    }
    #[doc = "Bit 24 - Data output enable for DIO11"]
    #[inline(always)]
    #[must_use]
    pub fn dio11(&mut self) -> Dio11W<Doe11_8Spec> {
        Dio11W::new(self, 24)
    }
}
#[doc = "Alias register for byte access to DOUT31_0\\[11:8\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`doe11_8::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`doe11_8::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Doe11_8Spec;
impl crate::RegisterSpec for Doe11_8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`doe11_8::R`](R) reader structure"]
impl crate::Readable for Doe11_8Spec {}
#[doc = "`write(|w| ..)` method takes [`doe11_8::W`](W) writer structure"]
impl crate::Writable for Doe11_8Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DOE11_8 to value 0"]
impl crate::Resettable for Doe11_8Spec {
    const RESET_VALUE: u32 = 0;
}
