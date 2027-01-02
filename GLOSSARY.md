# Glossary

## Shop Computer

The computer at a shop that runs Dukkana and holds that shop's operational data. In the initial product direction, it also hosts the local server that phones can reach over the shop's Wi-Fi.

## Local Use

Using Dukkana on the Shop Computer or through the shop's local network, without depending on a hosted Dukkana cloud service.

## Cloud Service

A Dukkana-operated hosted capability accessed over the internet, such as cloud backup or synchronization between branches. Cloud Services may require a subscription; they are separate from Local Use.

## Branch

A distinct shop location whose records and operations may need to be coordinated with other locations. Branch synchronization is a potential Cloud Service and is outside M0.

## Backup

A protected copy of shop data that can be used to recover it even after the original Shop Computer is lost or replaced.

## Restore

Replacing the current shop data with the data from a Backup on the original or a replacement Shop Computer, including one running a different supported desktop operating system. Restore does not merge records.

## Data Recovery Key

A secret held by the shop owner that enables recovery of protected Backups independently of the original Shop Computer. It is distinct from an account recovery code.

## Safety Backup

A Backup created before an operation that may replace or change the structure of existing shop data, so that the previous state can be recovered if needed.

## Audit Log

A record of significant shop-data, security and administration actions, including actions performed before individual user identities are available.

## User Account

An individual identity used to access Dukkana. A User Account remains associated with its past actions even after it is disabled.

## Owner

The single User Account entrusted with ultimate administration of a shop's Dukkana installation.

## Staff Account

A non-Owner User Account that may hold one or more staff Roles.

## Role

A named set of permitted operations assigned to a User Account.

## Session

A bounded period of authenticated access by a User Account.

## Owner Account Recovery Key

A secret used together with the Data Recovery Key to regain control of the Owner account when normal sign-in is unavailable.

## TOTP Recovery Code

A single-use alternative to the second factor during sign-in; it does not replace the password.

## Ownership Transfer

A change of the User Account entrusted with Owner authority, without creating a second Owner.
