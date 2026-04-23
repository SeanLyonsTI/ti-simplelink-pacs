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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fwram {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    S2rram = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mdmram = 0,
}
impl From<Fwram> for bool {
    #[inline(always)]
    fn from(variant: Fwram) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FWRAM` reader - Internal. Only to be used through TI provided API."]
pub type FwramR = crate::BitReader<Fwram>;
impl FwramR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fwram {
        match self.bits {
            true => Fwram::S2rram,
            false => Fwram::Mdmram,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_s2rram(&self) -> bool {
        *self == Fwram::S2rram
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mdmram(&self) -> bool {
        *self == Fwram::Mdmram
    }
}
#[doc = "Field `FWRAM` writer - Internal. Only to be used through TI provided API."]
pub type FwramW<'a, REG> = crate::BitWriter<'a, REG, Fwram>;
impl<'a, REG> FwramW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rram(self) -> &'a mut crate::W<REG> {
        self.variant(Fwram::S2rram)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmram(self) -> &'a mut crate::W<REG> {
        self.variant(Fwram::Mdmram)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dataram {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    S2rram = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mdmram = 0,
}
impl From<Dataram> for bool {
    #[inline(always)]
    fn from(variant: Dataram) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATARAM` reader - Internal. Only to be used through TI provided API."]
pub type DataramR = crate::BitReader<Dataram>;
impl DataramR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dataram {
        match self.bits {
            true => Dataram::S2rram,
            false => Dataram::Mdmram,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_s2rram(&self) -> bool {
        *self == Dataram::S2rram
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mdmram(&self) -> bool {
        *self == Dataram::Mdmram
    }
}
#[doc = "Field `DATARAM` writer - Internal. Only to be used through TI provided API."]
pub type DataramW<'a, REG> = crate::BitWriter<'a, REG, Dataram>;
impl<'a, REG> DataramW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rram(self) -> &'a mut crate::W<REG> {
        self.variant(Dataram::S2rram)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmram(self) -> &'a mut crate::W<REG> {
        self.variant(Dataram::Mdmram)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bank(&self) -> BankR {
        BankR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fwram(&self) -> FwramR {
        FwramR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dataram(&self) -> DataramR {
        DataramR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bank(&mut self) -> BankW<FwsrcSpec> {
        BankW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fwram(&mut self) -> FwramW<FwsrcSpec> {
        FwramW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dataram(&mut self) -> DataramW<FwsrcSpec> {
        DataramW::new(self, 2)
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
