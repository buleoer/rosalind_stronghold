

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("FASTA parsing error.")]
    FASTAParsingError(#[from] crate::fasta::Error),

    #[error("Rosalind parsing error.")]
    RosalindParsingError(#[from] crate::rosalind::Error),

    #[error("Protein Motif parsing error.")]
    ProteinMotifParsingError(#[from] crate::protein_motif::Error),

    #[error("Invalid RNA Codon.")]
    InvalidRNACodon(String),

    #[error("Invalid DNA Base.")]
    InvalidDNABase(char),

    #[error("No data.")]
    NoData,

    #[error("Invalid data")]
    InvalidData,
    
    #[error("Invalid UTF-8 data.")]
    InvalidUTF8Data(#[from] std::str::Utf8Error),

    #[error("Overflow.")]
    Overflow,

    #[error("Invalid Amino Acid.")]
    InvalidAminoAcid(char),
}

