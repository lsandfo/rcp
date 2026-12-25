# rcp
Lazy Tool to send one File over the network to another machine.


## Description
rcp is an alternative way to send one file over the Network to a machine. 

## Usage

|Mode |Usage |
|- |- |
|Sender | Give as Argument the target IP and the local File to send it to the target |
|Listener | Wait for a Sender to Connect to and Save the file in the current Directory |

rcp looks for e environment variable `RCP_KEY`, which is used as encryption password to send the data.
If this variable is not set, it will use "R3m0teCop5" as fallback.

