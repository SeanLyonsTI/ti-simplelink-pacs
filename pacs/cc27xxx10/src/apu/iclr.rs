#[doc = "Register `ICLR` writer"]
pub type W = crate::W<IclrSpec>;
#[doc = "Clear the APU API finish interrupt.\n\nValue on reset: 0"]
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
#[doc = "Field `API` writer - Clear the APU API finish interrupt."]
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
impl W {
    #[doc = "Bit 0 - Clear the APU API finish interrupt."]
    #[inline(always)]
    #[must_use]
    pub fn api(&mut self) -> ApiW<IclrSpec> {
        ApiW::new(self, 0)
    }
    #[doc = "Bit 1 - Software defined interrupt. Not in use."]
    #[inline(always)]
    #[must_use]
    pub fn soft1(&mut self) -> Soft1W<IclrSpec> {
        Soft1W::new(self, 1)
    }
    #[doc = "Bit 2 - Software defined interrupt. Not in use."]
    #[inline(always)]
    #[must_use]
    pub fn soft2(&mut self) -> Soft2W<IclrSpec> {
        Soft2W::new(self, 2)
    }
    #[doc = "Bit 3 - Hardware defined interrupt triggered on msgbox write."]
    #[inline(always)]
    #[must_use]
    pub fn msgbox(&mut self) -> MsgboxW<IclrSpec> {
        MsgboxW::new(self, 3)
    }
}
#[doc = "Interrupt flag clear register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IclrSpec;
impl crate::RegisterSpec for IclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`iclr::W`](W) writer structure"]
impl crate::Writable for IclrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ICLR to value 0"]
impl crate::Resettable for IclrSpec {
    const RESET_VALUE: u32 = 0;
}
