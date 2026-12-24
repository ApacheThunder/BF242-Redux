@Echo Off
@Echo Packing level file please wait!....
bf1942_r +makeArchive bf1942\levels\Operation_Road_Rage 1 1
Move C:bf1942\levels\Operation_Road_Rage.rfa C:
del C:bf1942\levels\*.lst
del bf1942.pid
Echo LST Files deleted...Exiting...
