import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CapybaraContract } from "../target/types/capybara_contract";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import { MPL_CORE_PROGRAM_ID } from "@metaplex-foundation/mpl-core";
import { signTransaction } from "@metaplex-foundation/umi";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
describe("capybara_contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.AnchorProvider.env();
  const program = anchor.workspace
    .CapybaraContract as Program<CapybaraContract>;
  const creatorWallet = anchor.Wallet.local();
  const userWallet = Keypair.fromSecretKey(bs58.decode("AodQj8WHqjvJ5xKPMGF3PYaRosFfexnRP7pWY9PWwv6aR1PReup79nuLzvarLgB9vwS2HMaujRNo6ENax24rpoo"));
  const nftMint = Keypair.generate();
  const capyTokenMint = new PublicKey(
    "GgE14zkUVi1qeqoEQWZRL6MYf8oqDzfD2c7dgDzagef3"
  );
  const [globalAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("global-account")],
    program.programId
  );
  const [vaultTokenAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("token-vault")],
    program.programId
  );
  const [boundedTokenAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("token-vault"), nftMint.publicKey.toBuffer()],
    program.programId
  );
  const nft_number = 3
  const [mintStatusAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("mint-status"), numberToUint8Array(nft_number)],
    program.programId
  );
  const collectionPubkey = new PublicKey("BfTcNCmamKPkRsi3UF5bfKUvnHb1rCJiKe3xxSspLZhU");
  console.log("initializerAccount", creatorWallet.publicKey.toBase58());
  console.log("globalAccount", globalAccount.toBase58());
  console.log("vaultTokenAccount", vaultTokenAccount.toBase58());
  console.log("boundedTokenAccount", boundedTokenAccount.toBase58());
  console.log("nftMint", nftMint.publicKey.toBase58());
  console.log("crayTokenMint", capyTokenMint.toBase58());
  console.log("userWallet", userWallet.publicKey.toBase58());
  console.log("programid", program.programId.toBase58());
  console.log("collection", collectionPubkey.toBase58());
  it("Create nft", async () => {
    // Add your test here.
    let tx = await program.methods
      .mintNft(new anchor.BN(nft_number))
      .accountsPartial({
        globalAccount: globalAccount,
        collection: collectionPubkey,
        nftMint: nftMint.publicKey,
        payer: userWallet.publicKey,
        vaultTokenAccount: vaultTokenAccount,
        boundedTokenAccount: boundedTokenAccount,
        crayTokenMint: capyTokenMint,
        mplCoreProgram: MPL_CORE_PROGRAM_ID,
        mintStatusAccount: mintStatusAccount
      })
      .signers([userWallet, nftMint])
      .rpc();
    // const latestBlockhash = await connection.getLatestBlockhash();
    // tx.recentBlockhash = latestBlockhash.blockhash;
    // tx.feePayer = creatorWallet.publicKey;
    // tx.sign(collection);
    // tx = await creatorWallet.signTransaction(tx);
    // const txHash = await connection.sendRawTransaction(tx.serialize());
    console.log("Your transaction signature", tx);
  });
});

function numberToUint8Array(value: number) {
  // Create an 8-byte ArrayBuffer
  const buffer = new ArrayBuffer(8);

  // Create a DataView for the buffer
  const view = new DataView(buffer);

  // Set the number as a 64-bit unsigned integer (BigInt)
  view.setBigUint64(0, BigInt(value), false); // true for little-endian

  // Convert the buffer to a Uint8Array
  return new Uint8Array(buffer);
}