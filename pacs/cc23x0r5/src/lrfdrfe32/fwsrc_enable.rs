#[doc = "Register `FWSRC_ENABLE` reader"]
pub type R = crate::R<FwsrcEnableSpec>;
#[doc = "Register `FWSRC_ENABLE` writer"]
pub type W = crate::W<FwsrcEnableSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Topsm> for bool {
    #[inline(always)]
    fn from(variant: Topsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSM` reader - Internal. Only to be used through TI provided API."]
pub type TopsmR = crate::BitReader<Topsm>;
impl TopsmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Topsm {
        match self.bits {
            true => Topsm::En,
            false => Topsm::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Topsm::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Topsm::Dis
    }
}
#[doc = "Field `TOPSM` writer - Internal. Only to be used through TI provided API."]
pub type TopsmW<'a, REG> = crate::BitWriter<'a, REG, Topsm>;
impl<'a, REG> TopsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loctim {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Loctim> for bool {
    #[inline(always)]
    fn from(variant: Loctim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOCTIM` reader - Internal. Only to be used through TI provided API."]
pub type LoctimR = crate::BitReader<Loctim>;
impl LoctimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Loctim {
        match self.bits {
            true => Loctim::En,
            false => Loctim::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Loctim::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Loctim::Dis
    }
}
#[doc = "Field `LOCTIM` writer - Internal. Only to be used through TI provided API."]
pub type LoctimW<'a, REG> = crate::BitWriter<'a, REG, Loctim>;
impl<'a, REG> LoctimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Loctim::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Loctim::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Acc0> for bool {
    #[inline(always)]
    fn from(variant: Acc0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACC0` reader - Internal. Only to be used through TI provided API."]
pub type Acc0R = crate::BitReader<Acc0>;
impl Acc0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Acc0 {
        match self.bits {
            true => Acc0::En,
            false => Acc0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Acc0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Acc0::Dis
    }
}
#[doc = "Field `ACC0` writer - Internal. Only to be used through TI provided API."]
pub type Acc0W<'a, REG> = crate::BitWriter<'a, REG, Acc0>;
impl<'a, REG> Acc0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Acc0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Acc0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Acc1> for bool {
    #[inline(always)]
    fn from(variant: Acc1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACC1` reader - Internal. Only to be used through TI provided API."]
pub type Acc1R = crate::BitReader<Acc1>;
impl Acc1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Acc1 {
        match self.bits {
            true => Acc1::En,
            false => Acc1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Acc1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Acc1::Dis
    }
}
#[doc = "Field `ACC1` writer - Internal. Only to be used through TI provided API."]
pub type Acc1W<'a, REG> = crate::BitWriter<'a, REG, Acc1>;
impl<'a, REG> Acc1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Acc1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Acc1::Dis)
    }
}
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
    Rferam = 0,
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
            false => Fwram::Rferam,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_s2rram(&self) -> bool {
        *self == Fwram::S2rram
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rferam(&self) -> bool {
        *self == Fwram::Rferam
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
    pub fn rferam(self) -> &'a mut crate::W<REG> {
        self.variant(Fwram::Rferam)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dataram {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    S2rram = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Rferam = 0,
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
            false => Dataram::Rferam,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_s2rram(&self) -> bool {
        *self == Dataram::S2rram
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rferam(&self) -> bool {
        *self == Dataram::Rferam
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
    pub fn rferam(self) -> &'a mut crate::W<REG> {
        self.variant(Dataram::Rferam)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsm(&self) -> TopsmR {
        TopsmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loctim(&self) -> LoctimR {
        LoctimR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc0(&self) -> Acc0R {
        Acc0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc1(&self) -> Acc1R {
        Acc1R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bank(&self) -> BankR {
        BankR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fwram(&self) -> FwramR {
        FwramR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dataram(&self) -> DataramR {
        DataramR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsm(&mut self) -> TopsmW<FwsrcEnableSpec> {
        TopsmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loctim(&mut self) -> LoctimW<FwsrcEnableSpec> {
        LoctimW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acc0(&mut self) -> Acc0W<FwsrcEnableSpec> {
        Acc0W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acc1(&mut self) -> Acc1W<FwsrcEnableSpec> {
        Acc1W::new(self, 3)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bank(&mut self) -> BankW<FwsrcEnableSpec> {
        BankW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fwram(&mut self) -> FwramW<FwsrcEnableSpec> {
        FwramW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dataram(&mut self) -> DataramW<FwsrcEnableSpec> {
        DataramW::new(self, 18)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fwsrc_enable::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fwsrc_enable::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FwsrcEnableSpec;
impl crate::RegisterSpec for FwsrcEnableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fwsrc_enable::R`](R) reader structure"]
impl crate::Readable for FwsrcEnableSpec {}
#[doc = "`write(|w| ..)` method takes [`fwsrc_enable::W`](W) writer structure"]
impl crate::Writable for FwsrcEnableSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FWSRC_ENABLE to value 0"]
impl crate::Resettable for FwsrcEnableSpec {
    const RESET_VALUE: u32 = 0;
}
