#[doc = "Register `FWSRC` reader"]
pub type R = crate::R<FwsrcSpec>;
#[doc = "Register `FWSRC` writer"]
pub type W = crate::W<FwsrcSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Bank> for bool {
    #[inline(always)]
    fn from(variant: Bank) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BANK` reader - Internal. Only to be used through TI provided API."]
pub type BankR = crate::BitReader<Bank>;
impl BankR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bank {
        match self.bits {
            true => Bank::One,
            false => Bank::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Bank::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Bank::Zero
    }
}
#[doc = "Field `BANK` writer - Internal. Only to be used through TI provided API."]
pub type BankW<'a, REG> = crate::BitWriter<'a, REG, Bank>;
impl<'a, REG> BankW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Bank::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Bank::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bank(&self) -> BankR {
        BankR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bank(&mut self) -> BankW<FwsrcSpec> {
        BankW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FwsrcSpec;
impl crate::RegisterSpec for FwsrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fwsrc::R`](R) reader structure"]
impl crate::Readable for FwsrcSpec {}
#[doc = "`write(|w| ..)` method takes [`fwsrc::W`](W) writer structure"]
impl crate::Writable for FwsrcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FWSRC to value 0"]
impl crate::Resettable for FwsrcSpec {
    const RESET_VALUE: u32 = 0;
}
