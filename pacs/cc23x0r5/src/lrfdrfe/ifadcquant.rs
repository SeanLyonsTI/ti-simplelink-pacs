#[doc = "Register `IFADCQUANT` reader"]
pub type R = crate::R<IfadcquantSpec>;
#[doc = "Register `IFADCQUANT` writer"]
pub type W = crate::W<IfadcquantSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Quantthr {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Ones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Quantthr> for u8 {
    #[inline(always)]
    fn from(variant: Quantthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Quantthr {
    type Ux = u8;
}
impl crate::IsEnum for Quantthr {}
#[doc = "Field `QUANTTHR` reader - Internal. Only to be used through TI provided API."]
pub type QuantthrR = crate::FieldReader<Quantthr>;
impl QuantthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Quantthr> {
        match self.bits {
            7 => Some(Quantthr::Ones),
            0 => Some(Quantthr::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Quantthr::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Quantthr::Zeros
    }
}
#[doc = "Field `QUANTTHR` writer - Internal. Only to be used through TI provided API."]
pub type QuantthrW<'a, REG> = crate::FieldWriter<'a, REG, 3, Quantthr>;
impl<'a, REG> QuantthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Quantthr::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Quantthr::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autocal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Autocal> for bool {
    #[inline(always)]
    fn from(variant: Autocal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTOCAL` reader - Internal. Only to be used through TI provided API."]
pub type AutocalR = crate::BitReader<Autocal>;
impl AutocalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Autocal {
        match self.bits {
            true => Autocal::En,
            false => Autocal::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Autocal::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Autocal::Dis
    }
}
#[doc = "Field `AUTOCAL` writer - Internal. Only to be used through TI provided API."]
pub type AutocalW<'a, REG> = crate::BitWriter<'a, REG, Autocal>;
impl<'a, REG> AutocalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Autocal::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Autocal::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgcalmi {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    DbgcalImodb = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    DbgcalImodp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    DbgcalImodn = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    DbgcalImodz = 0,
}
impl From<Dbgcalmi> for u8 {
    #[inline(always)]
    fn from(variant: Dbgcalmi) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgcalmi {
    type Ux = u8;
}
impl crate::IsEnum for Dbgcalmi {}
#[doc = "Field `DBGCALMI` reader - Internal. Only to be used through TI provided API."]
pub type DbgcalmiR = crate::FieldReader<Dbgcalmi>;
impl DbgcalmiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgcalmi {
        match self.bits {
            3 => Dbgcalmi::DbgcalImodb,
            2 => Dbgcalmi::DbgcalImodp,
            1 => Dbgcalmi::DbgcalImodn,
            0 => Dbgcalmi::DbgcalImodz,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodb(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodp(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodn(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_imodz(&self) -> bool {
        *self == Dbgcalmi::DbgcalImodz
    }
}
#[doc = "Field `DBGCALMI` writer - Internal. Only to be used through TI provided API."]
pub type DbgcalmiW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dbgcalmi, crate::Safe>;
impl<'a, REG> DbgcalmiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodb(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodp(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodn(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_imodz(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmi::DbgcalImodz)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgcalmq {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    DbgcalQmodb = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    DbgcalQmodp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    DbgcalQmodn = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    DbgcalQmodz = 0,
}
impl From<Dbgcalmq> for u8 {
    #[inline(always)]
    fn from(variant: Dbgcalmq) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgcalmq {
    type Ux = u8;
}
impl crate::IsEnum for Dbgcalmq {}
#[doc = "Field `DBGCALMQ` reader - Internal. Only to be used through TI provided API."]
pub type DbgcalmqR = crate::FieldReader<Dbgcalmq>;
impl DbgcalmqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgcalmq {
        match self.bits {
            3 => Dbgcalmq::DbgcalQmodb,
            2 => Dbgcalmq::DbgcalQmodp,
            1 => Dbgcalmq::DbgcalQmodn,
            0 => Dbgcalmq::DbgcalQmodz,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodb(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodp(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodn(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbgcal_qmodz(&self) -> bool {
        *self == Dbgcalmq::DbgcalQmodz
    }
}
#[doc = "Field `DBGCALMQ` writer - Internal. Only to be used through TI provided API."]
pub type DbgcalmqW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dbgcalmq, crate::Safe>;
impl<'a, REG> DbgcalmqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodb(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodp(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodn(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcal_qmodz(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalmq::DbgcalQmodz)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dbgcalleg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Neg = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Pos = 0,
}
impl From<Dbgcalleg> for bool {
    #[inline(always)]
    fn from(variant: Dbgcalleg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DBGCALLEG` reader - Internal. Only to be used through TI provided API."]
pub type DbgcallegR = crate::BitReader<Dbgcalleg>;
impl DbgcallegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgcalleg {
        match self.bits {
            true => Dbgcalleg::Neg,
            false => Dbgcalleg::Pos,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_neg(&self) -> bool {
        *self == Dbgcalleg::Neg
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pos(&self) -> bool {
        *self == Dbgcalleg::Pos
    }
}
#[doc = "Field `DBGCALLEG` writer - Internal. Only to be used through TI provided API."]
pub type DbgcallegW<'a, REG> = crate::BitWriter<'a, REG, Dbgcalleg>;
impl<'a, REG> DbgcallegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn neg(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalleg::Neg)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pos(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalleg::Pos)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgcalvalin {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Ones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Dbgcalvalin> for u8 {
    #[inline(always)]
    fn from(variant: Dbgcalvalin) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgcalvalin {
    type Ux = u8;
}
impl crate::IsEnum for Dbgcalvalin {}
#[doc = "Field `DBGCALVALIN` reader - Internal. Only to be used through TI provided API."]
pub type DbgcalvalinR = crate::FieldReader<Dbgcalvalin>;
impl DbgcalvalinR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dbgcalvalin> {
        match self.bits {
            31 => Some(Dbgcalvalin::Ones),
            0 => Some(Dbgcalvalin::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Dbgcalvalin::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Dbgcalvalin::Zeros
    }
}
#[doc = "Field `DBGCALVALIN` writer - Internal. Only to be used through TI provided API."]
pub type DbgcalvalinW<'a, REG> = crate::FieldWriter<'a, REG, 5, Dbgcalvalin>;
impl<'a, REG> DbgcalvalinW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalvalin::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dbgcalvalin::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Clkdlytrim {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Clkdlytrim> for u8 {
    #[inline(always)]
    fn from(variant: Clkdlytrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Clkdlytrim {
    type Ux = u8;
}
impl crate::IsEnum for Clkdlytrim {}
#[doc = "Field `CLKDLYTRIM` reader - Internal. Only to be used through TI provided API."]
pub type ClkdlytrimR = crate::FieldReader<Clkdlytrim>;
impl ClkdlytrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Clkdlytrim> {
        match self.bits {
            3 => Some(Clkdlytrim::Ones),
            0 => Some(Clkdlytrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Clkdlytrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Clkdlytrim::Zeros
    }
}
#[doc = "Field `CLKDLYTRIM` writer - Internal. Only to be used through TI provided API."]
pub type ClkdlytrimW<'a, REG> = crate::FieldWriter<'a, REG, 2, Clkdlytrim>;
impl<'a, REG> ClkdlytrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Clkdlytrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Clkdlytrim::Zeros)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn quantthr(&self) -> QuantthrR {
        QuantthrR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn autocal(&self) -> AutocalR {
        AutocalR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalmi(&self) -> DbgcalmiR {
        DbgcalmiR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalmq(&self) -> DbgcalmqR {
        DbgcalmqR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalleg(&self) -> DbgcallegR {
        DbgcallegR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgcalvalin(&self) -> DbgcalvalinR {
        DbgcalvalinR::new(((self.bits >> 9) & 0x1f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkdlytrim(&self) -> ClkdlytrimR {
        ClkdlytrimR::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn quantthr(&mut self) -> QuantthrW<IfadcquantSpec> {
        QuantthrW::new(self, 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn autocal(&mut self) -> AutocalW<IfadcquantSpec> {
        AutocalW::new(self, 3)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalmi(&mut self) -> DbgcalmiW<IfadcquantSpec> {
        DbgcalmiW::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalmq(&mut self) -> DbgcalmqW<IfadcquantSpec> {
        DbgcalmqW::new(self, 6)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalleg(&mut self) -> DbgcallegW<IfadcquantSpec> {
        DbgcallegW::new(self, 8)
    }
    #[doc = "Bits 9:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dbgcalvalin(&mut self) -> DbgcalvalinW<IfadcquantSpec> {
        DbgcalvalinW::new(self, 9)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkdlytrim(&mut self) -> ClkdlytrimW<IfadcquantSpec> {
        ClkdlytrimW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcquant::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcquant::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadcquantSpec;
impl crate::RegisterSpec for IfadcquantSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadcquant::R`](R) reader structure"]
impl crate::Readable for IfadcquantSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadcquant::W`](W) writer structure"]
impl crate::Writable for IfadcquantSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCQUANT to value 0"]
impl crate::Resettable for IfadcquantSpec {
    const RESET_VALUE: u32 = 0;
}
