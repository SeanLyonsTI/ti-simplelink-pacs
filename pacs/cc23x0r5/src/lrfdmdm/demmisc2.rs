#[doc = "Register `DEMMISC2` reader"]
pub type R = crate::R<Demmisc2Spec>;
#[doc = "Register `DEMMISC2` writer"]
pub type W = crate::W<Demmisc2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdiflimitrange {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pdiflimitrange> for bool {
    #[inline(always)]
    fn from(variant: Pdiflimitrange) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDIFLIMITRANGE` reader - Internal. Only to be used through TI provided API."]
pub type PdiflimitrangeR = crate::BitReader<Pdiflimitrange>;
impl PdiflimitrangeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdiflimitrange {
        match self.bits {
            true => Pdiflimitrange::En,
            false => Pdiflimitrange::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pdiflimitrange::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pdiflimitrange::Dis
    }
}
#[doc = "Field `PDIFLIMITRANGE` writer - Internal. Only to be used through TI provided API."]
pub type PdiflimitrangeW<'a, REG> = crate::BitWriter<'a, REG, Pdiflimitrange>;
impl<'a, REG> PdiflimitrangeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pdiflimitrange::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pdiflimitrange::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdifiqconjen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Pdifiqconjen> for bool {
    #[inline(always)]
    fn from(variant: Pdifiqconjen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDIFIQCONJEN` reader - Internal. Only to be used through TI provided API."]
pub type PdifiqconjenR = crate::BitReader<Pdifiqconjen>;
impl PdifiqconjenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdifiqconjen {
        match self.bits {
            true => Pdifiqconjen::On,
            false => Pdifiqconjen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Pdifiqconjen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Pdifiqconjen::Off
    }
}
#[doc = "Field `PDIFIQCONJEN` writer - Internal. Only to be used through TI provided API."]
pub type PdifiqconjenW<'a, REG> = crate::BitWriter<'a, REG, Pdifiqconjen>;
impl<'a, REG> PdifiqconjenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifiqconjen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifiqconjen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdifdespeck {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pdifdespeck> for bool {
    #[inline(always)]
    fn from(variant: Pdifdespeck) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDIFDESPECK` reader - Internal. Only to be used through TI provided API."]
pub type PdifdespeckR = crate::BitReader<Pdifdespeck>;
impl PdifdespeckR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdifdespeck {
        match self.bits {
            true => Pdifdespeck::En,
            false => Pdifdespeck::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pdifdespeck::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pdifdespeck::Dis
    }
}
#[doc = "Field `PDIFDESPECK` writer - Internal. Only to be used through TI provided API."]
pub type PdifdespeckW<'a, REG> = crate::BitWriter<'a, REG, Pdifdespeck>;
impl<'a, REG> PdifdespeckW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifdespeck::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pdifdespeck::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdiflinpreden {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Pdiflinpreden> for bool {
    #[inline(always)]
    fn from(variant: Pdiflinpreden) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDIFLINPREDEN` reader - Internal. Only to be used through TI provided API."]
pub type PdiflinpredenR = crate::BitReader<Pdiflinpreden>;
impl PdiflinpredenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdiflinpreden {
        match self.bits {
            true => Pdiflinpreden::On,
            false => Pdiflinpreden::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Pdiflinpreden::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Pdiflinpreden::Off
    }
}
#[doc = "Field `PDIFLINPREDEN` writer - Internal. Only to be used through TI provided API."]
pub type PdiflinpredenW<'a, REG> = crate::BitWriter<'a, REG, Pdiflinpreden>;
impl<'a, REG> PdiflinpredenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Pdiflinpreden::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Pdiflinpreden::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stimteagain {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Div4 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Div8 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Div16 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Div32 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div64 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div128 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div256 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div512 = 0,
}
impl From<Stimteagain> for u8 {
    #[inline(always)]
    fn from(variant: Stimteagain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Stimteagain {
    type Ux = u8;
}
impl crate::IsEnum for Stimteagain {}
#[doc = "Field `STIMTEAGAIN` reader - Internal. Only to be used through TI provided API."]
pub type StimteagainR = crate::FieldReader<Stimteagain>;
impl StimteagainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stimteagain {
        match self.bits {
            7 => Stimteagain::Div4,
            6 => Stimteagain::Div8,
            5 => Stimteagain::Div16,
            4 => Stimteagain::Div32,
            3 => Stimteagain::Div64,
            2 => Stimteagain::Div128,
            1 => Stimteagain::Div256,
            0 => Stimteagain::Div512,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Stimteagain::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div8(&self) -> bool {
        *self == Stimteagain::Div8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Stimteagain::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Stimteagain::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Stimteagain::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Stimteagain::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Stimteagain::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div512(&self) -> bool {
        *self == Stimteagain::Div512
    }
}
#[doc = "Field `STIMTEAGAIN` writer - Internal. Only to be used through TI provided API."]
pub type StimteagainW<'a, REG> = crate::FieldWriter<'a, REG, 3, Stimteagain, crate::Safe>;
impl<'a, REG> StimteagainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div8(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div512(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteagain::Div512)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stimteaperiod {
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Sym128 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Sym64 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Sym32 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Sym16 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Sym8 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sym4 = 0,
}
impl From<Stimteaperiod> for u8 {
    #[inline(always)]
    fn from(variant: Stimteaperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Stimteaperiod {
    type Ux = u8;
}
impl crate::IsEnum for Stimteaperiod {}
#[doc = "Field `STIMTEAPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type StimteaperiodR = crate::FieldReader<Stimteaperiod>;
impl StimteaperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Stimteaperiod> {
        match self.bits {
            5 => Some(Stimteaperiod::Sym128),
            4 => Some(Stimteaperiod::Sym64),
            3 => Some(Stimteaperiod::Sym32),
            2 => Some(Stimteaperiod::Sym16),
            1 => Some(Stimteaperiod::Sym8),
            0 => Some(Stimteaperiod::Sym4),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym128(&self) -> bool {
        *self == Stimteaperiod::Sym128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym64(&self) -> bool {
        *self == Stimteaperiod::Sym64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym32(&self) -> bool {
        *self == Stimteaperiod::Sym32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym16(&self) -> bool {
        *self == Stimteaperiod::Sym16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym8(&self) -> bool {
        *self == Stimteaperiod::Sym8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym4(&self) -> bool {
        *self == Stimteaperiod::Sym4
    }
}
#[doc = "Field `STIMTEAPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type StimteaperiodW<'a, REG> = crate::FieldWriter<'a, REG, 3, Stimteaperiod>;
impl<'a, REG> StimteaperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym128(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteaperiod::Sym128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym64(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteaperiod::Sym64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym32(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteaperiod::Sym32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym16(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteaperiod::Sym16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym8(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteaperiod::Sym8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym4(self) -> &'a mut crate::W<REG> {
        self.variant(Stimteaperiod::Sym4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stimestonly {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Stimestonly> for bool {
    #[inline(always)]
    fn from(variant: Stimestonly) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STIMESTONLY` reader - Internal. Only to be used through TI provided API."]
pub type StimestonlyR = crate::BitReader<Stimestonly>;
impl StimestonlyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stimestonly {
        match self.bits {
            true => Stimestonly::En,
            false => Stimestonly::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Stimestonly::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Stimestonly::Dis
    }
}
#[doc = "Field `STIMESTONLY` writer - Internal. Only to be used through TI provided API."]
pub type StimestonlyW<'a, REG> = crate::BitWriter<'a, REG, Stimestonly>;
impl<'a, REG> StimestonlyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stimestonly::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stimestonly::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stimbypass {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Stimbypass> for bool {
    #[inline(always)]
    fn from(variant: Stimbypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STIMBYPASS` reader - Internal. Only to be used through TI provided API."]
pub type StimbypassR = crate::BitReader<Stimbypass>;
impl StimbypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stimbypass {
        match self.bits {
            true => Stimbypass::En,
            false => Stimbypass::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Stimbypass::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Stimbypass::Dis
    }
}
#[doc = "Field `STIMBYPASS` writer - Internal. Only to be used through TI provided API."]
pub type StimbypassW<'a, REG> = crate::BitWriter<'a, REG, Stimbypass>;
impl<'a, REG> StimbypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stimbypass::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stimbypass::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mafcgain {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mafcgain> for u8 {
    #[inline(always)]
    fn from(variant: Mafcgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mafcgain {
    type Ux = u8;
}
impl crate::IsEnum for Mafcgain {}
#[doc = "Field `MAFCGAIN` reader - Internal. Only to be used through TI provided API."]
pub type MafcgainR = crate::FieldReader<Mafcgain>;
impl MafcgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mafcgain> {
        match self.bits {
            3 => Some(Mafcgain::Allones),
            0 => Some(Mafcgain::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mafcgain::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mafcgain::Allzeros
    }
}
#[doc = "Field `MAFCGAIN` writer - Internal. Only to be used through TI provided API."]
pub type MafcgainW<'a, REG> = crate::FieldWriter<'a, REG, 2, Mafcgain>;
impl<'a, REG> MafcgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Mafcgain::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Mafcgain::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mlserun {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mlserun> for bool {
    #[inline(always)]
    fn from(variant: Mlserun) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MLSERUN` reader - Internal. Only to be used through TI provided API."]
pub type MlserunR = crate::BitReader<Mlserun>;
impl MlserunR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mlserun {
        match self.bits {
            true => Mlserun::En,
            false => Mlserun::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mlserun::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mlserun::Dis
    }
}
#[doc = "Field `MLSERUN` writer - Internal. Only to be used through TI provided API."]
pub type MlserunW<'a, REG> = crate::BitWriter<'a, REG, Mlserun>;
impl<'a, REG> MlserunW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mlserun::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mlserun::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdiflimitrange(&self) -> PdiflimitrangeR {
        PdiflimitrangeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdifiqconjen(&self) -> PdifiqconjenR {
        PdifiqconjenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdifdespeck(&self) -> PdifdespeckR {
        PdifdespeckR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdiflinpreden(&self) -> PdiflinpredenR {
        PdiflinpredenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stimteagain(&self) -> StimteagainR {
        StimteagainR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 7:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stimteaperiod(&self) -> StimteaperiodR {
        StimteaperiodR::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stimestonly(&self) -> StimestonlyR {
        StimestonlyR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stimbypass(&self) -> StimbypassR {
        StimbypassR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafcgain(&self) -> MafcgainR {
        MafcgainR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mlserun(&self) -> MlserunR {
        MlserunR::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdiflimitrange(&mut self) -> PdiflimitrangeW<Demmisc2Spec> {
        PdiflimitrangeW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdifiqconjen(&mut self) -> PdifiqconjenW<Demmisc2Spec> {
        PdifiqconjenW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdifdespeck(&mut self) -> PdifdespeckW<Demmisc2Spec> {
        PdifdespeckW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdiflinpreden(&mut self) -> PdiflinpredenW<Demmisc2Spec> {
        PdiflinpredenW::new(self, 3)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stimteagain(&mut self) -> StimteagainW<Demmisc2Spec> {
        StimteagainW::new(self, 4)
    }
    #[doc = "Bits 7:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stimteaperiod(&mut self) -> StimteaperiodW<Demmisc2Spec> {
        StimteaperiodW::new(self, 7)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stimestonly(&mut self) -> StimestonlyW<Demmisc2Spec> {
        StimestonlyW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stimbypass(&mut self) -> StimbypassW<Demmisc2Spec> {
        StimbypassW::new(self, 11)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafcgain(&mut self) -> MafcgainW<Demmisc2Spec> {
        MafcgainW::new(self, 12)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlserun(&mut self) -> MlserunW<Demmisc2Spec> {
        MlserunW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmisc2Spec;
impl crate::RegisterSpec for Demmisc2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmisc2::R`](R) reader structure"]
impl crate::Readable for Demmisc2Spec {}
#[doc = "`write(|w| ..)` method takes [`demmisc2::W`](W) writer structure"]
impl crate::Writable for Demmisc2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMISC2 to value 0"]
impl crate::Resettable for Demmisc2Spec {
    const RESET_VALUE: u32 = 0;
}
