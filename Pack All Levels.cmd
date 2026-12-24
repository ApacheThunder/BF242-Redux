@Echo off
Echo Ready to Pack all levels...
pause
cls
Echo Packing Dalian Plant...
bf1942_r +makeArchive bf1942\levels\Dalian_Plant 1 1
Move bf1942\levels\Dalian_Plant.rfa C:
Echo Packing Midnight Sun...
bf1942_r +makeArchive bf1942\levels\Midnight_Sun 1 1
Move bf1942\levels\Midnight_Sun.rfa C:
Echo Packing Operation Harvest...
bf1942_r +makeArchive bf1942\levels\Operation_Harvest 1 1
Move bf1942\levels\Operation_Harvest.rfa C:
Echo Packing Operation Road Rage...
bf1942_r +makeArchive bf1942\levels\Operation_Road_Rage 1 1
Move bf1942\levels\Operation_Road_Rage.rfa C:
Echo Packing Strike at Karkand...
bf1942_r +makeArchive bf1942\levels\Strike_at_Karkand 1 1
Move bf1942\levels\Strike_at_Karkand.rfa C:
del bf1942\levels\*.lst
del *.pid
Echo.
Echo.
Echo Finished packing levels..
pause