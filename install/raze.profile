# Goes to /etc/sailjail/permissions: what Raze needs besides the permissions in raze.desktop.

# Raze's settings, saved games and screenshots
mkdir ${HOME}/.config/raze
whitelist ${HOME}/.config/raze
# what it printed when it last ran
mkdir ${HOME}/.cache/raze
whitelist ${HOME}/.cache/raze
# what the launcher remembers: the last game and when each was played
mkdir ${HOME}/.local/share/sharan-games
whitelist ${HOME}/.local/share/sharan-games

# ~/games, where Raze 0.1.1 looked for games, read only; Documents/Games and memory cards come with the permissions
whitelist ${HOME}/games
read-only ${HOME}/games
