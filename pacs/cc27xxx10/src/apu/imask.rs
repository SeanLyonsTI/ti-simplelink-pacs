#[doc = "Register `IMASK` reader"]
pub type R = crate::R<ImaskSpec>;
#[doc = "Register `IMASK` writer"]
pub type W = crate::W<ImaskSpec>;
#[doc = "APU API finished mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Api {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Api> for bool {
    #[inline(always)]
    fn from(variant: Api) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `API` reader - APU API finished mask."]
pub type ApiR = crate::BitReader<Api>;
impl ApiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Api {
        match self.bits {
            true => Api::Yes,
            false => Api::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Api::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Api::Zero
    }
}
#[doc = "Field `API` writer - APU API finished mask."]
pub type ApiW<'a, REG> = crate::BitWriter<'a, REG, Api>;
impl<'a, REG> ApiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Api::Yes)
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Api::Zero)
    }
}
#[doc = "Software defined interrupt. Not in use.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft1 {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Soft1> for bool {
    #[inline(always)]
    fn from(variant: Soft1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT1` reader - Software defined interrupt. Not in use."]
pub type Soft1R = crate::BitReader<Soft1>;
impl Soft1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Soft1 {
        match self.bits {
            true => Soft1::Yes,
            false => Soft1::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Soft1::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Soft1::Zero
    }
}
#[doc = "Field `SOFT1` writer - Software defined interrupt. Not in use."]
pub type Soft1W<'a, REG> = crate::BitWriter<'a, REG, Soft1>;
impl<'a, REG> Soft1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Soft1::Yes)
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Soft1::Zero)
    }
}
#[doc = "Software defined interrupt. Not in use.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft2 {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Soft2> for bool {
    #[inline(always)]
    fn from(variant: Soft2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT2` reader - Software defined interrupt. Not in use."]
pub type Soft2R = crate::BitReader<Soft2>;
impl Soft2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Soft2 {
        match self.bits {
            true => Soft2::Yes,
            false => Soft2::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Soft2::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Soft2::Zero
    }
}
#[doc = "Field `SOFT2` writer - Software defined interrupt. Not in use."]
pub type Soft2W<'a, REG> = crate::BitWriter<'a, REG, Soft2>;
impl<'a, REG> Soft2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Soft2::Yes)
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Soft2::Zero)
    }
}
#[doc = "Hardware defined interrupt triggered on msgbox write.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msgbox {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Msgbox> for bool {
    #[inline(always)]
    fn from(variant: Msgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MSGBOX` reader - Hardware defined interrupt triggered on msgbox write."]
pub type MsgboxR = crate::BitReader<Msgbox>;
impl MsgboxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Msgbox {
        match self.bits {
            true => Msgbox::Yes,
            false => Msgbox::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Msgbox::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Msgbox::Zero
    }
}
#[doc = "Field `MSGBOX` writer - Hardware defined interrupt triggered on msgbox write."]
pub type MsgboxW<'a, REG> = crate::BitWriter<'a, REG, Msgbox>;
impl<'a, REG> MsgboxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Msgbox::Yes)
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Msgbox::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - APU API finished mask."]
    #[inline(always)]
    pub fn api(&self) -> ApiR {
        ApiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Software defined interrupt. Not in use."]
    #[inline(always)]
    pub fn soft1(&self) -> Soft1R {
        Soft1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Software defined interrupt. Not in use."]
    #[inline(always)]
    pub fn soft2(&self) -> Soft2R {
        Soft2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Hardware defined interrupt triggered on msgbox write."]
    #[inline(always)]
    pub fn msgbox(&self) -> MsgboxR {
        MsgboxR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - APU API finished mask."]
    #[inline(always)]
    #[must_use]
    pub fn api(&mut self) -> ApiW<ImaskSpec> {
        ApiW::new(self, 0)
    }
    #[doc = "Bit 1 - Software defined interrupt. Not in use."]
    #[inline(always)]
    #[must_use]
    pub fn soft1(&mut self) -> Soft1W<ImaskSpec> {
        Soft1W::new(self, 1)
    }
    #[doc = "Bit 2 - Software defined interrupt. Not in use."]
    #[inline(always)]
    #[must_use]
    pub fn soft2(&mut self) -> Soft2W<ImaskSpec> {
        Soft2W::new(self, 2)
    }
    #[doc = "Bit 3 - Hardware defined interrupt triggered on msgbox write."]
    #[inline(always)]
    #[must_use]
    pub fn msgbox(&mut self) -> MsgboxW<ImaskSpec> {
        MsgboxW::new(self, 3)
    }
}
#[doc = "Interrupt mask register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ImaskSpec;
impl crate::RegisterSpec for ImaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`imask::R`](R) reader structure"]
impl crate::Readable for ImaskSpec {}
#[doc = "`write(|w| ..)` method takes [`imask::W`](W) writer structure"]
impl crate::Writable for ImaskSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IMASK to value 0"]
impl crate::Resettable for ImaskSpec {
    const RESET_VALUE: u32 = 0;
}
