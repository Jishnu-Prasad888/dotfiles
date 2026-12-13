-- HTML / CSS / Emmet, on top of the typescript, tailwind, eslint and prettier
-- extras enabled in lazyvim.json (manage those with :LazyExtras).
return {
  {
    "neovim/nvim-lspconfig",
    opts = {
      servers = {
        html = {},
        cssls = {},
        emmet_language_server = {},
      },
    },
  },
  {
    "nvim-treesitter/nvim-treesitter",
    opts = { ensure_installed = { "css", "scss" } },
  },
}
