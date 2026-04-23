#[doc = "Register `FLBLCK` reader"]
pub type R = crate::R<FlblckSpec>;
#[doc = "Register `FLBLCK` writer"]
pub type W = crate::W<FlblckSpec>;
#[doc = "Flash Access\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    #[doc = "1: Block"]
    Block = 1,
    #[doc = "0: Allow"]
    Allow = 0,
}
impl From<Access> for bool {
    #[inline(always)]
    fn from(variant: Access) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCESS` reader - Flash Access"]
pub type AccessR = crate::BitReader<Access>;
impl AccessR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Access {
        match self.bits {
            true => Access::Block,
            false => Access::Allow,
        }
    }
    #[doc = "Block"]
    #[inline(always)]
    pub fn is_block(&self) -> bool {
        *self == Access::Block
    }
    #[doc = "Allow"]
    #[inline(always)]
    pub fn is_allow(&self) -> bool {
        *self == Access::Allow
    }
}
#[doc = "Field `ACCESS` writer - Flash Access"]
pub type AccessW<'a, REG> = crate::BitWriter<'a, REG, Access>;
impl<'a, REG> AccessW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Block"]
    #[inline(always)]
    pub fn block(self) -> &'a mut crate::W<REG> {
        self.variant(Access::Block)
    }
    #[doc = "Allow"]
    #[inline(always)]
    pub fn allow(self) -> &'a mut crate::W<REG> {
        self.variant(Access::Allow)
    }
}
impl R {
    #[doc = "Bit 0 - Flash Access"]
    #[inline(always)]
    pub fn access(&self) -> AccessR {
        AccessR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Flash Access"]
    #[inline(always)]
    #[must_use]
    pub fn access(&mut self) -> AccessW<FlblckSpec> {
        AccessW::new(self, 0)
    }
}
#[doc = "Flash Block. This register is used to block user read, write and erase operation to flash. This register is sticky 1 and writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flblck::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`flblck::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlblckSpec;
impl crate::RegisterSpec for FlblckSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flblck::R`](R) reader structure"]
impl crate::Readable for FlblckSpec {}
#[doc = "`write(|w| ..)` method takes [`flblck::W`](W) writer structure"]
impl crate::Writable for FlblckSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FLBLCK to value 0"]
impl crate::Resettable for FlblckSpec {
    const RESET_VALUE: u32 = 0;
}
