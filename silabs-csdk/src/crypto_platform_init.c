#if defined(TF_PSA_CRYPTO_CONFIG_FILE)
#include "sl_psa_crypto.h"
#else
#include "sl_mbedtls.h"
#endif
#include "psa/crypto.h"
#include "sl_se_manager.h"
#include "sli_protocol_crypto.h"
#include "sli_crypto.h"

void silabs_crypto_platform_init(void)
{
#if defined(TF_PSA_CRYPTO_CONFIG_FILE)
  sl_psa_crypto_init();
#else
  sl_mbedtls_init();
  (void)sl_se_init();
#endif
  (void)psa_crypto_init();
  (void)sli_protocol_crypto_init();
  (void)sli_crypto_init();
  sli_aes_seed_mask();
}
