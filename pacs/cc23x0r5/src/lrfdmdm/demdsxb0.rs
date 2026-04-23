#[doc = "Register `DEMDSXB0` reader"]
pub type R = crate::R<Demdsxb0Spec>;
#[doc = "Register `DEMDSXB0` writer"]
pub type W = crate::W<Demdsxb0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B1srcsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafi = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B1srcsel> for bool {
    #[inline(always)]
    fn from(variant: B1srcsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `B1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B1srcselR = crate::BitReader<B1srcsel>;
impl B1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B1srcsel {
        match self.bits {
            true => B1srcsel::Mafi,
            false => B1srcsel::Input,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == B1srcsel::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B1srcsel::Input
    }
}
#[doc = "Field `B1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B1srcselW<'a, REG> = crate::BitWriter<'a, REG, B1srcsel>;
impl<'a, REG> B1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B2srcsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fife = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B2srcsel> for bool {
    #[inline(always)]
    fn from(variant: B2srcsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `B2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B2srcselR = crate::BitReader<B2srcsel>;
impl B2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B2srcsel {
        match self.bits {
            true => B2srcsel::Fife,
            false => B2srcsel::Input,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == B2srcsel::Fife
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B2srcsel::Input
    }
}
#[doc = "Field `B2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B2srcselW<'a, REG> = crate::BitWriter<'a, REG, B2srcsel>;
impl<'a, REG> B2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Fife)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outsrcsel1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafi = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Fife = 0,
}
impl From<Outsrcsel1> for bool {
    #[inline(always)]
    fn from(variant: Outsrcsel1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUTSRCSEL1` reader - Internal. Only to be used through TI provided API."]
pub type Outsrcsel1R = crate::BitReader<Outsrcsel1>;
impl Outsrcsel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Outsrcsel1 {
        match self.bits {
            true => Outsrcsel1::Mafi,
            false => Outsrcsel1::Fife,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == Outsrcsel1::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == Outsrcsel1::Fife
    }
}
#[doc = "Field `OUTSRCSEL1` writer - Internal. Only to be used through TI provided API."]
pub type Outsrcsel1W<'a, REG> = crate::BitWriter<'a, REG, Outsrcsel1>;
impl<'a, REG> Outsrcsel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel1::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel1::Fife)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outsrcsel2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafi = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Fife = 0,
}
impl From<Outsrcsel2> for bool {
    #[inline(always)]
    fn from(variant: Outsrcsel2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUTSRCSEL2` reader - Internal. Only to be used through TI provided API."]
pub type Outsrcsel2R = crate::BitReader<Outsrcsel2>;
impl Outsrcsel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Outsrcsel2 {
        match self.bits {
            true => Outsrcsel2::Mafi,
            false => Outsrcsel2::Fife,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == Outsrcsel2::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == Outsrcsel2::Fife
    }
}
#[doc = "Field `OUTSRCSEL2` writer - Internal. Only to be used through TI provided API."]
pub type Outsrcsel2W<'a, REG> = crate::BitWriter<'a, REG, Outsrcsel2>;
impl<'a, REG> Outsrcsel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel2::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsel2::Fife)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out1passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Out1passthrough> for bool {
    #[inline(always)]
    fn from(variant: Out1passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUT1PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Out1passthroughR = crate::BitReader<Out1passthrough>;
impl Out1passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Out1passthrough {
        match self.bits {
            true => Out1passthrough::One,
            false => Out1passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Out1passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Out1passthrough::Zero
    }
}
#[doc = "Field `OUT1PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Out1passthroughW<'a, REG> = crate::BitWriter<'a, REG, Out1passthrough>;
impl<'a, REG> Out1passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Out1passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Out1passthrough::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out2passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Out2passthrough> for bool {
    #[inline(always)]
    fn from(variant: Out2passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUT2PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Out2passthroughR = crate::BitReader<Out2passthrough>;
impl Out2passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Out2passthrough {
        match self.bits {
            true => Out2passthrough::One,
            false => Out2passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Out2passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Out2passthrough::Zero
    }
}
#[doc = "Field `OUT2PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Out2passthroughW<'a, REG> = crate::BitWriter<'a, REG, Out2passthrough>;
impl<'a, REG> Out2passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Out2passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Out2passthrough::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b1srcsel(&self) -> B1srcselR {
        B1srcselR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b2srcsel(&self) -> B2srcselR {
        B2srcselR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsel1(&self) -> Outsrcsel1R {
        Outsrcsel1R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsel2(&self) -> Outsrcsel2R {
        Outsrcsel2R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out1passthrough(&self) -> Out1passthroughR {
        Out1passthroughR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out2passthrough(&self) -> Out2passthroughR {
        Out2passthroughR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b1srcsel(&mut self) -> B1srcselW<Demdsxb0Spec> {
        B1srcselW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b2srcsel(&mut self) -> B2srcselW<Demdsxb0Spec> {
        B2srcselW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn outsrcsel1(&mut self) -> Outsrcsel1W<Demdsxb0Spec> {
        Outsrcsel1W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn outsrcsel2(&mut self) -> Outsrcsel2W<Demdsxb0Spec> {
        Outsrcsel2W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out1passthrough(&mut self) -> Out1passthroughW<Demdsxb0Spec> {
        Out1passthroughW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out2passthrough(&mut self) -> Out2passthroughW<Demdsxb0Spec> {
        Out2passthroughW::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsxb0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsxb0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsxb0Spec;
impl crate::RegisterSpec for Demdsxb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsxb0::R`](R) reader structure"]
impl crate::Readable for Demdsxb0Spec {}
#[doc = "`write(|w| ..)` method takes [`demdsxb0::W`](W) writer structure"]
impl crate::Writable for Demdsxb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMDSXB0 to value 0"]
impl crate::Resettable for Demdsxb0Spec {
    const RESET_VALUE: u32 = 0;
}
