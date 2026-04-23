#[doc = "Register `AUTOCFG` reader"]
pub type R = crate::R<AutocfgSpec>;
#[doc = "Register `AUTOCFG` writer"]
pub type W = crate::W<AutocfgSpec>;
#[doc = "Trigger Electronic Codebook This field specifies one or more actions that indirectly trigger AES operation. It is allowed to configure this field with an OR-combination of supported enums.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trgaes {
    #[doc = "8: Write to BUF3 will schedule to trigger single action once STA.STATE is or becomes IDLE. Subsequent writes do not trigger action unless this setting is written again to this field."]
    Wrbuf3s = 8,
    #[doc = "4: All writes to BUF3 will schedule to trigger action once STA.STATE is or becomes IDLE, only when AUTOCFG.CTRSIZE = DIS"]
    Wrbuf3 = 4,
    #[doc = "2: All reads of TXT3 or TXTXBUF3 trigger action, only when STA.STATE = IDLE"]
    Rdtxt3 = 2,
    #[doc = "1: All writes to TXT3 or TXTX3 trigger action, only when STA.STATE = IDLE"]
    Wrtxt3 = 1,
    #[doc = "0: No user action indirectly triggers AES operation"]
    Dis = 0,
}
impl From<Trgaes> for u8 {
    #[inline(always)]
    fn from(variant: Trgaes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trgaes {
    type Ux = u8;
}
impl crate::IsEnum for Trgaes {}
#[doc = "Field `TRGAES` reader - Trigger Electronic Codebook This field specifies one or more actions that indirectly trigger AES operation. It is allowed to configure this field with an OR-combination of supported enums."]
pub type TrgaesR = crate::FieldReader<Trgaes>;
impl TrgaesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trgaes> {
        match self.bits {
            8 => Some(Trgaes::Wrbuf3s),
            4 => Some(Trgaes::Wrbuf3),
            2 => Some(Trgaes::Rdtxt3),
            1 => Some(Trgaes::Wrtxt3),
            0 => Some(Trgaes::Dis),
            _ => None,
        }
    }
    #[doc = "Write to BUF3 will schedule to trigger single action once STA.STATE is or becomes IDLE. Subsequent writes do not trigger action unless this setting is written again to this field."]
    #[inline(always)]
    pub fn is_wrbuf3s(&self) -> bool {
        *self == Trgaes::Wrbuf3s
    }
    #[doc = "All writes to BUF3 will schedule to trigger action once STA.STATE is or becomes IDLE, only when AUTOCFG.CTRSIZE = DIS"]
    #[inline(always)]
    pub fn is_wrbuf3(&self) -> bool {
        *self == Trgaes::Wrbuf3
    }
    #[doc = "All reads of TXT3 or TXTXBUF3 trigger action, only when STA.STATE = IDLE"]
    #[inline(always)]
    pub fn is_rdtxt3(&self) -> bool {
        *self == Trgaes::Rdtxt3
    }
    #[doc = "All writes to TXT3 or TXTX3 trigger action, only when STA.STATE = IDLE"]
    #[inline(always)]
    pub fn is_wrtxt3(&self) -> bool {
        *self == Trgaes::Wrtxt3
    }
    #[doc = "No user action indirectly triggers AES operation"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Trgaes::Dis
    }
}
#[doc = "Field `TRGAES` writer - Trigger Electronic Codebook This field specifies one or more actions that indirectly trigger AES operation. It is allowed to configure this field with an OR-combination of supported enums."]
pub type TrgaesW<'a, REG> = crate::FieldWriter<'a, REG, 4, Trgaes>;
impl<'a, REG> TrgaesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Write to BUF3 will schedule to trigger single action once STA.STATE is or becomes IDLE. Subsequent writes do not trigger action unless this setting is written again to this field."]
    #[inline(always)]
    pub fn wrbuf3s(self) -> &'a mut crate::W<REG> {
        self.variant(Trgaes::Wrbuf3s)
    }
    #[doc = "All writes to BUF3 will schedule to trigger action once STA.STATE is or becomes IDLE, only when AUTOCFG.CTRSIZE = DIS"]
    #[inline(always)]
    pub fn wrbuf3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgaes::Wrbuf3)
    }
    #[doc = "All reads of TXT3 or TXTXBUF3 trigger action, only when STA.STATE = IDLE"]
    #[inline(always)]
    pub fn rdtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgaes::Rdtxt3)
    }
    #[doc = "All writes to TXT3 or TXTX3 trigger action, only when STA.STATE = IDLE"]
    #[inline(always)]
    pub fn wrtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgaes::Wrtxt3)
    }
    #[doc = "No user action indirectly triggers AES operation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Trgaes::Dis)
    }
}
#[doc = "AES Source This field specifies the data source to hardware-triggered AES operations. Non-enumerated values are not supported and ignored.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aessrc {
    #[doc = "3: TXT = AES(KEY, TXT XOR BUF)"]
    Txtxbuf = 3,
    #[doc = "2: TXT = AES(KEY,BUF)"]
    Buf = 2,
    #[doc = "1: TXT = AES(KEY,TXT)"]
    Txt = 1,
}
impl From<Aessrc> for u8 {
    #[inline(always)]
    fn from(variant: Aessrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aessrc {
    type Ux = u8;
}
impl crate::IsEnum for Aessrc {}
#[doc = "Field `AESSRC` reader - AES Source This field specifies the data source to hardware-triggered AES operations. Non-enumerated values are not supported and ignored."]
pub type AessrcR = crate::FieldReader<Aessrc>;
impl AessrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Aessrc> {
        match self.bits {
            3 => Some(Aessrc::Txtxbuf),
            2 => Some(Aessrc::Buf),
            1 => Some(Aessrc::Txt),
            _ => None,
        }
    }
    #[doc = "TXT = AES(KEY, TXT XOR BUF)"]
    #[inline(always)]
    pub fn is_txtxbuf(&self) -> bool {
        *self == Aessrc::Txtxbuf
    }
    #[doc = "TXT = AES(KEY,BUF)"]
    #[inline(always)]
    pub fn is_buf(&self) -> bool {
        *self == Aessrc::Buf
    }
    #[doc = "TXT = AES(KEY,TXT)"]
    #[inline(always)]
    pub fn is_txt(&self) -> bool {
        *self == Aessrc::Txt
    }
}
#[doc = "Field `AESSRC` writer - AES Source This field specifies the data source to hardware-triggered AES operations. Non-enumerated values are not supported and ignored."]
pub type AessrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Aessrc>;
impl<'a, REG> AessrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "TXT = AES(KEY, TXT XOR BUF)"]
    #[inline(always)]
    pub fn txtxbuf(self) -> &'a mut crate::W<REG> {
        self.variant(Aessrc::Txtxbuf)
    }
    #[doc = "TXT = AES(KEY,BUF)"]
    #[inline(always)]
    pub fn buf(self) -> &'a mut crate::W<REG> {
        self.variant(Aessrc::Buf)
    }
    #[doc = "TXT = AES(KEY,TXT)"]
    #[inline(always)]
    pub fn txt(self) -> &'a mut crate::W<REG> {
        self.variant(Aessrc::Txt)
    }
}
#[doc = "Trigger for TXT This field determines if and when hardware automatically XORs BUF into TXT. Non-enumerated values are not supported and ignored. It is allowed to configure this field with an OR-combination of supported enums.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trgtxt {
    #[doc = "2: Hardware XORs content of BUF into TXT upon read of TXTXBUF3"]
    Rdtxtxbuf3 = 2,
    #[doc = "1: Hardware XORs content of BUF into TXT upon read of TXT3"]
    Rdtxt3 = 1,
    #[doc = "0: No hardware update of TXT"]
    Dis = 0,
}
impl From<Trgtxt> for u8 {
    #[inline(always)]
    fn from(variant: Trgtxt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trgtxt {
    type Ux = u8;
}
impl crate::IsEnum for Trgtxt {}
#[doc = "Field `TRGTXT` reader - Trigger for TXT This field determines if and when hardware automatically XORs BUF into TXT. Non-enumerated values are not supported and ignored. It is allowed to configure this field with an OR-combination of supported enums."]
pub type TrgtxtR = crate::FieldReader<Trgtxt>;
impl TrgtxtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trgtxt> {
        match self.bits {
            2 => Some(Trgtxt::Rdtxtxbuf3),
            1 => Some(Trgtxt::Rdtxt3),
            0 => Some(Trgtxt::Dis),
            _ => None,
        }
    }
    #[doc = "Hardware XORs content of BUF into TXT upon read of TXTXBUF3"]
    #[inline(always)]
    pub fn is_rdtxtxbuf3(&self) -> bool {
        *self == Trgtxt::Rdtxtxbuf3
    }
    #[doc = "Hardware XORs content of BUF into TXT upon read of TXT3"]
    #[inline(always)]
    pub fn is_rdtxt3(&self) -> bool {
        *self == Trgtxt::Rdtxt3
    }
    #[doc = "No hardware update of TXT"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Trgtxt::Dis
    }
}
#[doc = "Field `TRGTXT` writer - Trigger for TXT This field determines if and when hardware automatically XORs BUF into TXT. Non-enumerated values are not supported and ignored. It is allowed to configure this field with an OR-combination of supported enums."]
pub type TrgtxtW<'a, REG> = crate::FieldWriter<'a, REG, 2, Trgtxt>;
impl<'a, REG> TrgtxtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Hardware XORs content of BUF into TXT upon read of TXTXBUF3"]
    #[inline(always)]
    pub fn rdtxtxbuf3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgtxt::Rdtxtxbuf3)
    }
    #[doc = "Hardware XORs content of BUF into TXT upon read of TXT3"]
    #[inline(always)]
    pub fn rdtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgtxt::Rdtxt3)
    }
    #[doc = "No hardware update of TXT"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Trgtxt::Dis)
    }
}
#[doc = "Counter Endianness Specifies Endianness of counter\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctrendn {
    #[doc = "1: Specifies Big Endian Counter Carry will flow from octet 'n' to octet 'n-1'"]
    Bigendian = 1,
    #[doc = "0: Specifies Little Endian Counter Carry will flow from octet 'n' to octet 'n+1'"]
    Littleendian = 0,
}
impl From<Ctrendn> for bool {
    #[inline(always)]
    fn from(variant: Ctrendn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTRENDN` reader - Counter Endianness Specifies Endianness of counter"]
pub type CtrendnR = crate::BitReader<Ctrendn>;
impl CtrendnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctrendn {
        match self.bits {
            true => Ctrendn::Bigendian,
            false => Ctrendn::Littleendian,
        }
    }
    #[doc = "Specifies Big Endian Counter Carry will flow from octet 'n' to octet 'n-1'"]
    #[inline(always)]
    pub fn is_bigendian(&self) -> bool {
        *self == Ctrendn::Bigendian
    }
    #[doc = "Specifies Little Endian Counter Carry will flow from octet 'n' to octet 'n+1'"]
    #[inline(always)]
    pub fn is_littleendian(&self) -> bool {
        *self == Ctrendn::Littleendian
    }
}
#[doc = "Field `CTRENDN` writer - Counter Endianness Specifies Endianness of counter"]
pub type CtrendnW<'a, REG> = crate::BitWriter<'a, REG, Ctrendn>;
impl<'a, REG> CtrendnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Specifies Big Endian Counter Carry will flow from octet 'n' to octet 'n-1'"]
    #[inline(always)]
    pub fn bigendian(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrendn::Bigendian)
    }
    #[doc = "Specifies Little Endian Counter Carry will flow from octet 'n' to octet 'n+1'"]
    #[inline(always)]
    pub fn littleendian(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrendn::Littleendian)
    }
}
#[doc = "Counter Alignment Specifies alignment of counter\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctralign {
    #[doc = "1: Indicates right aligned counter Not applicable when counter size is 128-bit For 128-bit counter, all octets will be considered If right aligned, octet 8-15 will be considered based on endianness and counter size"]
    Rightalign = 1,
    #[doc = "0: Indicates Left Aligned Counter Not applicable for 128-bit counter size. For 128-bit counter, all octets will be considered When left aligned,,octet 0-7 will be considered , based on counter size and endianness"]
    Leftalign = 0,
}
impl From<Ctralign> for bool {
    #[inline(always)]
    fn from(variant: Ctralign) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTRALIGN` reader - Counter Alignment Specifies alignment of counter"]
pub type CtralignR = crate::BitReader<Ctralign>;
impl CtralignR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctralign {
        match self.bits {
            true => Ctralign::Rightalign,
            false => Ctralign::Leftalign,
        }
    }
    #[doc = "Indicates right aligned counter Not applicable when counter size is 128-bit For 128-bit counter, all octets will be considered If right aligned, octet 8-15 will be considered based on endianness and counter size"]
    #[inline(always)]
    pub fn is_rightalign(&self) -> bool {
        *self == Ctralign::Rightalign
    }
    #[doc = "Indicates Left Aligned Counter Not applicable for 128-bit counter size. For 128-bit counter, all octets will be considered When left aligned,,octet 0-7 will be considered , based on counter size and endianness"]
    #[inline(always)]
    pub fn is_leftalign(&self) -> bool {
        *self == Ctralign::Leftalign
    }
}
#[doc = "Field `CTRALIGN` writer - Counter Alignment Specifies alignment of counter"]
pub type CtralignW<'a, REG> = crate::BitWriter<'a, REG, Ctralign>;
impl<'a, REG> CtralignW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Indicates right aligned counter Not applicable when counter size is 128-bit For 128-bit counter, all octets will be considered If right aligned, octet 8-15 will be considered based on endianness and counter size"]
    #[inline(always)]
    pub fn rightalign(self) -> &'a mut crate::W<REG> {
        self.variant(Ctralign::Rightalign)
    }
    #[doc = "Indicates Left Aligned Counter Not applicable for 128-bit counter size. For 128-bit counter, all octets will be considered When left aligned,,octet 0-7 will be considered , based on counter size and endianness"]
    #[inline(always)]
    pub fn leftalign(self) -> &'a mut crate::W<REG> {
        self.variant(Ctralign::Leftalign)
    }
}
#[doc = "Counter Size Configures size of counter as either 8,16,32,64 or 128 Non-enumerated values are not supported and ignored\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ctrsize {
    #[doc = "5: Configures counter size as 128-bit"]
    Ctr128 = 5,
    #[doc = "4: Configures counter size as 64-bit"]
    Ctr64 = 4,
    #[doc = "3: Configures counter size as 32-bit"]
    Ctr32 = 3,
    #[doc = "2: Configures counter size as 16-bit"]
    Ctr16 = 2,
    #[doc = "1: Configures counter size as 8-bit"]
    Ctr8 = 1,
    #[doc = "0: Disable CTR operation"]
    Dis = 0,
}
impl From<Ctrsize> for u8 {
    #[inline(always)]
    fn from(variant: Ctrsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ctrsize {
    type Ux = u8;
}
impl crate::IsEnum for Ctrsize {}
#[doc = "Field `CTRSIZE` reader - Counter Size Configures size of counter as either 8,16,32,64 or 128 Non-enumerated values are not supported and ignored"]
pub type CtrsizeR = crate::FieldReader<Ctrsize>;
impl CtrsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ctrsize> {
        match self.bits {
            5 => Some(Ctrsize::Ctr128),
            4 => Some(Ctrsize::Ctr64),
            3 => Some(Ctrsize::Ctr32),
            2 => Some(Ctrsize::Ctr16),
            1 => Some(Ctrsize::Ctr8),
            0 => Some(Ctrsize::Dis),
            _ => None,
        }
    }
    #[doc = "Configures counter size as 128-bit"]
    #[inline(always)]
    pub fn is_ctr128(&self) -> bool {
        *self == Ctrsize::Ctr128
    }
    #[doc = "Configures counter size as 64-bit"]
    #[inline(always)]
    pub fn is_ctr64(&self) -> bool {
        *self == Ctrsize::Ctr64
    }
    #[doc = "Configures counter size as 32-bit"]
    #[inline(always)]
    pub fn is_ctr32(&self) -> bool {
        *self == Ctrsize::Ctr32
    }
    #[doc = "Configures counter size as 16-bit"]
    #[inline(always)]
    pub fn is_ctr16(&self) -> bool {
        *self == Ctrsize::Ctr16
    }
    #[doc = "Configures counter size as 8-bit"]
    #[inline(always)]
    pub fn is_ctr8(&self) -> bool {
        *self == Ctrsize::Ctr8
    }
    #[doc = "Disable CTR operation"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctrsize::Dis
    }
}
#[doc = "Field `CTRSIZE` writer - Counter Size Configures size of counter as either 8,16,32,64 or 128 Non-enumerated values are not supported and ignored"]
pub type CtrsizeW<'a, REG> = crate::FieldWriter<'a, REG, 3, Ctrsize>;
impl<'a, REG> CtrsizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Configures counter size as 128-bit"]
    #[inline(always)]
    pub fn ctr128(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrsize::Ctr128)
    }
    #[doc = "Configures counter size as 64-bit"]
    #[inline(always)]
    pub fn ctr64(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrsize::Ctr64)
    }
    #[doc = "Configures counter size as 32-bit"]
    #[inline(always)]
    pub fn ctr32(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrsize::Ctr32)
    }
    #[doc = "Configures counter size as 16-bit"]
    #[inline(always)]
    pub fn ctr16(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrsize::Ctr16)
    }
    #[doc = "Configures counter size as 8-bit"]
    #[inline(always)]
    pub fn ctr8(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrsize::Ctr8)
    }
    #[doc = "Disable CTR operation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctrsize::Dis)
    }
}
#[doc = "Bus Halt This field decides if bus halts on access to KEY, TXT, BUF, TXTX and TXTXBUF when STA.STATE = BUSY.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bushalt {
    #[doc = "1: Enable bus halt When STA.STATE = BUSY, access to KEY, TXT, TXTX, TXTXBUF halt the bus until STA.STATE = IDLE. When STA.STATE = BUSY and if either STA.BUFSTA = FULL or AUTOCFG.CTRSIZE != DISABLE, access to BUF halts the bus until STA.STATE = IDLE."]
    En = 1,
    #[doc = "0: Disable bus halt When STA.STATE = BUSY, writes to KEY, TXT, TXTX are ignored, reads from TXT, TXTXBUF return zero. When STA.STATE = BUSY and if either STA.BUFSTA = FULL or AUTOCFG.CTRSIZE != DISABLE, writes to BUF are ignored, reads return zero."]
    Dis = 0,
}
impl From<Bushalt> for bool {
    #[inline(always)]
    fn from(variant: Bushalt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSHALT` reader - Bus Halt This field decides if bus halts on access to KEY, TXT, BUF, TXTX and TXTXBUF when STA.STATE = BUSY."]
pub type BushaltR = crate::BitReader<Bushalt>;
impl BushaltR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bushalt {
        match self.bits {
            true => Bushalt::En,
            false => Bushalt::Dis,
        }
    }
    #[doc = "Enable bus halt When STA.STATE = BUSY, access to KEY, TXT, TXTX, TXTXBUF halt the bus until STA.STATE = IDLE. When STA.STATE = BUSY and if either STA.BUFSTA = FULL or AUTOCFG.CTRSIZE != DISABLE, access to BUF halts the bus until STA.STATE = IDLE."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bushalt::En
    }
    #[doc = "Disable bus halt When STA.STATE = BUSY, writes to KEY, TXT, TXTX are ignored, reads from TXT, TXTXBUF return zero. When STA.STATE = BUSY and if either STA.BUFSTA = FULL or AUTOCFG.CTRSIZE != DISABLE, writes to BUF are ignored, reads return zero."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bushalt::Dis
    }
}
#[doc = "Field `BUSHALT` writer - Bus Halt This field decides if bus halts on access to KEY, TXT, BUF, TXTX and TXTXBUF when STA.STATE = BUSY."]
pub type BushaltW<'a, REG> = crate::BitWriter<'a, REG, Bushalt>;
impl<'a, REG> BushaltW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable bus halt When STA.STATE = BUSY, access to KEY, TXT, TXTX, TXTXBUF halt the bus until STA.STATE = IDLE. When STA.STATE = BUSY and if either STA.BUFSTA = FULL or AUTOCFG.CTRSIZE != DISABLE, access to BUF halts the bus until STA.STATE = IDLE."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bushalt::En)
    }
    #[doc = "Disable bus halt When STA.STATE = BUSY, writes to KEY, TXT, TXTX are ignored, reads from TXT, TXTXBUF return zero. When STA.STATE = BUSY and if either STA.BUFSTA = FULL or AUTOCFG.CTRSIZE != DISABLE, writes to BUF are ignored, reads return zero."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bushalt::Dis)
    }
}
#[doc = "Clear AES Done This field enables auto-clear of RIS.AESDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 .\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clraesdn {
    #[doc = "1: Enable auto-clear of RIS.AESDONE interrupt"]
    En = 1,
    #[doc = "0: Disable auto-clear of RIS.AESDONE interrupt"]
    Dis = 0,
}
impl From<Clraesdn> for bool {
    #[inline(always)]
    fn from(variant: Clraesdn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLRAESDN` reader - Clear AES Done This field enables auto-clear of RIS.AESDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ClraesdnR = crate::BitReader<Clraesdn>;
impl ClraesdnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clraesdn {
        match self.bits {
            true => Clraesdn::En,
            false => Clraesdn::Dis,
        }
    }
    #[doc = "Enable auto-clear of RIS.AESDONE interrupt"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clraesdn::En
    }
    #[doc = "Disable auto-clear of RIS.AESDONE interrupt"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clraesdn::Dis
    }
}
#[doc = "Field `CLRAESDN` writer - Clear AES Done This field enables auto-clear of RIS.AESDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ClraesdnW<'a, REG> = crate::BitWriter<'a, REG, Clraesdn>;
impl<'a, REG> ClraesdnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable auto-clear of RIS.AESDONE interrupt"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clraesdn::En)
    }
    #[doc = "Disable auto-clear of RIS.AESDONE interrupt"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clraesdn::Dis)
    }
}
#[doc = "Clear AES Start This field enables auto-clear of RIS.AESSTART interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 .\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clraesst {
    #[doc = "1: Enable auto-clear of RIS.AESSTART interrupt"]
    En = 1,
    #[doc = "0: Disable auto-clear of RIS.AESSTART interrupt"]
    Dis = 0,
}
impl From<Clraesst> for bool {
    #[inline(always)]
    fn from(variant: Clraesst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLRAESST` reader - Clear AES Start This field enables auto-clear of RIS.AESSTART interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ClraesstR = crate::BitReader<Clraesst>;
impl ClraesstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clraesst {
        match self.bits {
            true => Clraesst::En,
            false => Clraesst::Dis,
        }
    }
    #[doc = "Enable auto-clear of RIS.AESSTART interrupt"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clraesst::En
    }
    #[doc = "Disable auto-clear of RIS.AESSTART interrupt"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clraesst::Dis
    }
}
#[doc = "Field `CLRAESST` writer - Clear AES Start This field enables auto-clear of RIS.AESSTART interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ClraesstW<'a, REG> = crate::BitWriter<'a, REG, Clraesst>;
impl<'a, REG> ClraesstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable auto-clear of RIS.AESSTART interrupt"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clraesst::En)
    }
    #[doc = "Disable auto-clear of RIS.AESSTART interrupt"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clraesst::Dis)
    }
}
#[doc = "This field enables auto-clear of RIS.CHADONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 .\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chadnclr {
    #[doc = "1: Enable auto-clear of RIS.CHADONE interrupt"]
    En = 1,
    #[doc = "0: Disable auto-clear of RIS.CHADONE interrupt"]
    Dis = 0,
}
impl From<Chadnclr> for bool {
    #[inline(always)]
    fn from(variant: Chadnclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHADNCLR` reader - This field enables auto-clear of RIS.CHADONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ChadnclrR = crate::BitReader<Chadnclr>;
impl ChadnclrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chadnclr {
        match self.bits {
            true => Chadnclr::En,
            false => Chadnclr::Dis,
        }
    }
    #[doc = "Enable auto-clear of RIS.CHADONE interrupt"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Chadnclr::En
    }
    #[doc = "Disable auto-clear of RIS.CHADONE interrupt"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Chadnclr::Dis
    }
}
#[doc = "Field `CHADNCLR` writer - This field enables auto-clear of RIS.CHADONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ChadnclrW<'a, REG> = crate::BitWriter<'a, REG, Chadnclr>;
impl<'a, REG> ChadnclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable auto-clear of RIS.CHADONE interrupt"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Chadnclr::En)
    }
    #[doc = "Disable auto-clear of RIS.CHADONE interrupt"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Chadnclr::Dis)
    }
}
#[doc = "This field enable auto-clear of RIS.CHBDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 .\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chbdnclr {
    #[doc = "1: Enable auto-clear of RIS.CHBDONE interrupt"]
    En = 1,
    #[doc = "0: Disable auto-clear of RIS.CHBDONE interrupt"]
    Dis = 0,
}
impl From<Chbdnclr> for bool {
    #[inline(always)]
    fn from(variant: Chbdnclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHBDNCLR` reader - This field enable auto-clear of RIS.CHBDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ChbdnclrR = crate::BitReader<Chbdnclr>;
impl ChbdnclrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chbdnclr {
        match self.bits {
            true => Chbdnclr::En,
            false => Chbdnclr::Dis,
        }
    }
    #[doc = "Enable auto-clear of RIS.CHBDONE interrupt"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Chbdnclr::En
    }
    #[doc = "Disable auto-clear of RIS.CHBDONE interrupt"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Chbdnclr::Dis
    }
}
#[doc = "Field `CHBDNCLR` writer - This field enable auto-clear of RIS.CHBDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
pub type ChbdnclrW<'a, REG> = crate::BitWriter<'a, REG, Chbdnclr>;
impl<'a, REG> ChbdnclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable auto-clear of RIS.CHBDONE interrupt"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Chbdnclr::En)
    }
    #[doc = "Disable auto-clear of RIS.CHBDONE interrupt"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Chbdnclr::Dis)
    }
}
impl R {
    #[doc = "Bits 0:3 - Trigger Electronic Codebook This field specifies one or more actions that indirectly trigger AES operation. It is allowed to configure this field with an OR-combination of supported enums."]
    #[inline(always)]
    pub fn trgaes(&self) -> TrgaesR {
        TrgaesR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - AES Source This field specifies the data source to hardware-triggered AES operations. Non-enumerated values are not supported and ignored."]
    #[inline(always)]
    pub fn aessrc(&self) -> AessrcR {
        AessrcR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Trigger for TXT This field determines if and when hardware automatically XORs BUF into TXT. Non-enumerated values are not supported and ignored. It is allowed to configure this field with an OR-combination of supported enums."]
    #[inline(always)]
    pub fn trgtxt(&self) -> TrgtxtR {
        TrgtxtR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 17 - Counter Endianness Specifies Endianness of counter"]
    #[inline(always)]
    pub fn ctrendn(&self) -> CtrendnR {
        CtrendnR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Counter Alignment Specifies alignment of counter"]
    #[inline(always)]
    pub fn ctralign(&self) -> CtralignR {
        CtralignR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:21 - Counter Size Configures size of counter as either 8,16,32,64 or 128 Non-enumerated values are not supported and ignored"]
    #[inline(always)]
    pub fn ctrsize(&self) -> CtrsizeR {
        CtrsizeR::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bit 24 - Bus Halt This field decides if bus halts on access to KEY, TXT, BUF, TXTX and TXTXBUF when STA.STATE = BUSY."]
    #[inline(always)]
    pub fn bushalt(&self) -> BushaltR {
        BushaltR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Clear AES Done This field enables auto-clear of RIS.AESDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    pub fn clraesdn(&self) -> ClraesdnR {
        ClraesdnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Clear AES Start This field enables auto-clear of RIS.AESSTART interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    pub fn clraesst(&self) -> ClraesstR {
        ClraesstR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - This field enables auto-clear of RIS.CHADONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    pub fn chadnclr(&self) -> ChadnclrR {
        ChadnclrR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - This field enable auto-clear of RIS.CHBDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    pub fn chbdnclr(&self) -> ChbdnclrR {
        ChbdnclrR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - Trigger Electronic Codebook This field specifies one or more actions that indirectly trigger AES operation. It is allowed to configure this field with an OR-combination of supported enums."]
    #[inline(always)]
    #[must_use]
    pub fn trgaes(&mut self) -> TrgaesW<AutocfgSpec> {
        TrgaesW::new(self, 0)
    }
    #[doc = "Bits 4:5 - AES Source This field specifies the data source to hardware-triggered AES operations. Non-enumerated values are not supported and ignored."]
    #[inline(always)]
    #[must_use]
    pub fn aessrc(&mut self) -> AessrcW<AutocfgSpec> {
        AessrcW::new(self, 4)
    }
    #[doc = "Bits 8:9 - Trigger for TXT This field determines if and when hardware automatically XORs BUF into TXT. Non-enumerated values are not supported and ignored. It is allowed to configure this field with an OR-combination of supported enums."]
    #[inline(always)]
    #[must_use]
    pub fn trgtxt(&mut self) -> TrgtxtW<AutocfgSpec> {
        TrgtxtW::new(self, 8)
    }
    #[doc = "Bit 17 - Counter Endianness Specifies Endianness of counter"]
    #[inline(always)]
    #[must_use]
    pub fn ctrendn(&mut self) -> CtrendnW<AutocfgSpec> {
        CtrendnW::new(self, 17)
    }
    #[doc = "Bit 18 - Counter Alignment Specifies alignment of counter"]
    #[inline(always)]
    #[must_use]
    pub fn ctralign(&mut self) -> CtralignW<AutocfgSpec> {
        CtralignW::new(self, 18)
    }
    #[doc = "Bits 19:21 - Counter Size Configures size of counter as either 8,16,32,64 or 128 Non-enumerated values are not supported and ignored"]
    #[inline(always)]
    #[must_use]
    pub fn ctrsize(&mut self) -> CtrsizeW<AutocfgSpec> {
        CtrsizeW::new(self, 19)
    }
    #[doc = "Bit 24 - Bus Halt This field decides if bus halts on access to KEY, TXT, BUF, TXTX and TXTXBUF when STA.STATE = BUSY."]
    #[inline(always)]
    #[must_use]
    pub fn bushalt(&mut self) -> BushaltW<AutocfgSpec> {
        BushaltW::new(self, 24)
    }
    #[doc = "Bit 25 - Clear AES Done This field enables auto-clear of RIS.AESDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    #[must_use]
    pub fn clraesdn(&mut self) -> ClraesdnW<AutocfgSpec> {
        ClraesdnW::new(self, 25)
    }
    #[doc = "Bit 26 - Clear AES Start This field enables auto-clear of RIS.AESSTART interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    #[must_use]
    pub fn clraesst(&mut self) -> ClraesstW<AutocfgSpec> {
        ClraesstW::new(self, 26)
    }
    #[doc = "Bit 27 - This field enables auto-clear of RIS.CHADONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    #[must_use]
    pub fn chadnclr(&mut self) -> ChadnclrW<AutocfgSpec> {
        ChadnclrW::new(self, 27)
    }
    #[doc = "Bit 28 - This field enable auto-clear of RIS.CHBDONE interrupt on read/write of TXT3/BUF3/TXTX3/TXTXBUF3 ."]
    #[inline(always)]
    #[must_use]
    pub fn chbdnclr(&mut self) -> ChbdnclrW<AutocfgSpec> {
        ChbdnclrW::new(self, 28)
    }
}
#[doc = "Automatic Configuration This register configures automatic hardware updates to TXT and BUF. Configure this register to reduce software overhead during cipher modes.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`autocfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`autocfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AutocfgSpec;
impl crate::RegisterSpec for AutocfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`autocfg::R`](R) reader structure"]
impl crate::Readable for AutocfgSpec {}
#[doc = "`write(|w| ..)` method takes [`autocfg::W`](W) writer structure"]
impl crate::Writable for AutocfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AUTOCFG to value 0"]
impl crate::Resettable for AutocfgSpec {
    const RESET_VALUE: u32 = 0;
}
